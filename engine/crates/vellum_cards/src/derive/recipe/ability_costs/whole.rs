//! Openings for the parts of a cost that every earlier opening leaves in doubt, played after
//! all of them so that no earlier scenario's number changes. Each board holds what the whole
//! cost takes, so that only the part in question decides the outcome:
//! - an ability with {T} beside another part, whose source starts tapped;
//! - a permanent chosen to pay that each alternative of the cost's filter accepts alone;
//! - an ability that exiles its source, or an Aura's ability, stopped on the stack, since its
//!   effect then moves the same permanents that its cost did.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, Chosen, Comparison, Condition, CostAction, CostPart,
    Face, FaceIx, Filter, ManaColor, ManaCost, Measure, Node, Objects, PlayerDesignation, Players,
    Subtype, TargetKind, Types, Zone,
};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, Assertion, P0, P1, Permanent};
use vellum_scenario_types::ME;

use super::super::Opening;
use super::super::opening::{lands_for_mana_spent, one_colored_spell, source_name};
use super::contrasts::{admit_fodder, clear_p0_non_source, sacrifice_token};
use super::targeted::{
    ability_combat_step, ability_spell_target_filter, matching_spell_for_stack, one_short_lands,
    prepare_non_stack_targets, setup_opponent_spell, tap_source,
};
use super::{admit_spare, spare_sources};
use crate::derive::play::Stimulus;
use crate::derive::position::partners::payment;
use crate::derive::position::{LAST_TURN, Place, TURN};
use crate::{CARDS, names, props};

pub(in crate::derive) fn whole_cost_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(f) = place else {
            continue;
        };
        let face = def.face(f);
        for (i, ability) in face.abilities.iter().enumerate() {
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            if !ability.zones().contains(Zone::Battlefield) || ability.cost().mana.x != 0 {
                continue;
            }
            let at = Costed {
                def,
                place,
                face,
                index,
                ability,
            };
            match ability.kind() {
                AbilityKind::Activated => {
                    at.pay_each_way(&mut out);
                    out.extend(at.one_mana_short());
                    out.extend(at.activate_while_tapped());
                }
                AbilityKind::Mana => out.extend(at.tap_for_mana_while_tapped()),
                _ => {}
            }
        }
    }
    aura_costs(def, &mut out);
    out
}

/// An ability of a permanent, with what it takes to play it.
struct Costed {
    def: &'static CardDef,
    place: Place,
    face: &'static Face,
    index: u8,
    ability: &'static Ability,
}

impl Costed {
    fn chosen(&self) -> impl Iterator<Item = (CostAction, Chosen)> {
        self.ability
            .cost()
            .parts()
            .iter()
            .filter_map(|part| match *part {
                CostPart::Chosen(action, chosen) => Some((action, chosen)),
                _ => None,
            })
    }

    /// The permanents that can pay the cost's first chosen part, one for each alternative of its
    /// filter, or nothing where the cost chooses no permanent.
    fn fodders(&self) -> Vec<Permanent> {
        self.chosen()
            .find(|(_, chosen)| chosen.zone == Zone::Battlefield)
            .map_or_else(Vec::new, |(_, chosen)| payment(self.def, chosen.filter))
    }

    /// A board with `lands`, what the cost chooses, what the condition asks for and a target.
    /// `fodder` stands for what the first chosen part takes. `None` where this module can't set
    /// that up.
    fn board(
        &self,
        label: &str,
        lands: &[Permanent],
        fodder: Option<Permanent>,
    ) -> Option<Opening> {
        let def = self.def;
        let mut out = Opening::new(def, self.place, format!("{label} ability {}", self.index));
        let mut board = lands.to_vec();
        if self.begins_earlier() {
            // The oracles play the whole turn, so the source's echo has to be paid first.
            let echo = ManaCost {
                x: 0,
                ..def.front().cost
            };
            board.extend(lands_for_mana_spent(echo, ManaCost::NONE)?);
        } else {
            out.start = out.start.at(TURN, P0, TurnStep::PrecombatMain);
        }
        clear_p0_non_source(&mut out, def);
        let mut fodder = fodder;
        for (_, chosen) in self.chosen() {
            let Measure::Count(n) = chosen.measure else {
                return None;
            };
            match chosen.zone {
                Zone::Battlefield => {
                    let paid = fodder
                        .take()
                        .or_else(|| payment(def, chosen.filter).first().copied())?;
                    board.extend(std::iter::repeat_n(paid, usize::from(n)));
                    if !paid.token {
                        out.admit(def, paid.card);
                    }
                }
                Zone::Graveyard => out.graveyard_cards(def, chosen.filter, n)?,
                _ => return None,
            }
        }
        if let Some(condition) = self.ability.condition() {
            meet(def, condition, &mut board, &mut out)?;
        }
        out.fund(def, &board);
        for permanent in &board {
            // Funding leaves out of the interaction what was not in play yet.
            if !permanent.token && !out.start.interaction.contains(&permanent.card) {
                out.admit(def, permanent.card);
            }
        }
        Some(out)
    }

    /// Give each target a candidate. False where none of the starting objects can be one.
    fn aim(&self, out: &mut Opening) -> bool {
        prepare_non_stack_targets(out, self.def, self.place, self.ability);
        !self
            .ability
            .targets()
            .iter()
            .any(|t| !t.optional && matches!(t.kind, TargetKind::Spell | TargetKind::Ability))
    }

    /// Whether the source's own trigger makes its scenarios start in the turn before.
    fn begins_earlier(&self) -> bool {
        !Opening::new(self.def, self.place, "probe")
            .stimuli
            .is_empty()
    }

    fn lands(&self) -> Option<Vec<Permanent>> {
        lands_for_mana_spent(self.ability.cost().mana, ManaCost::NONE)
    }

    fn activate(&self) -> Action {
        Action::activate(P0, source_name(self.def, self.place), self.index)
    }

    /// Whether the earlier openings leave this cost in doubt: they pay a creature for "Sacrifice
    /// a creature" from the main phase and nothing else.
    fn hard_to_pay(&self) -> bool {
        self.ability.condition().is_some_and(meets)
            || self.exiles_source()
            || self.chosen().any(|(action, chosen)| {
                action == CostAction::Tap
                    || chosen.zone == Zone::Graveyard
                    || chosen.filter != Filter::Types(Types::CREATURE)
            })
    }

    fn exiles_source(&self) -> bool {
        self.ability
            .cost()
            .parts()
            .contains(&CostPart::This(CostAction::Exile))
    }

    /// Pay the cost with a permanent of each kind it accepts, in turn.
    fn pay_each_way(&self, openings: &mut Vec<Opening>) {
        if !self.hard_to_pay() || ability_combat_step(self.ability).is_some() {
            return;
        }
        let Some(lands) = self.lands() else {
            return;
        };
        let mut fodders: Vec<_> = self.fodders().into_iter().map(Some).collect();
        if fodders.is_empty() {
            fodders.push(None);
        }
        if let Some(out) = self.pay_with_a_token(&lands) {
            openings.push(out);
        }
        for fodder in fodders {
            let label = fodder.map_or_else(
                || "pay the whole cost of".to_owned(),
                |p| format!("pay with {} for", p.card),
            );
            let Some(mut out) = self.board(&label, &lands, fodder) else {
                continue;
            };
            if let Some(filter) = ability_spell_target_filter(self.ability) {
                let Some((spell, spell_lands)) = matching_spell_for_stack(self.def, filter) else {
                    continue;
                };
                out.start = out.start.at(TURN + 1, P1, TurnStep::PrecombatMain);
                setup_opponent_spell(&mut out, self.def, spell, &spell_lands);
                out.stimuli = vec![
                    Stimulus::Act(Action::cast(P1, spell)),
                    Stimulus::TryRespond(P0, self.activate()),
                ];
            } else {
                if !self.aim(&mut out) {
                    continue;
                }
                out.stimuli.push(Stimulus::Try(self.activate()));
                if self.exiles_source() && self.ability.targets().is_empty() {
                    out.stimuli.push(Stimulus::Hold);
                }
            }
            openings.push(out);
        }
    }

    /// Pay with a token that is no creature, for a cost that takes "another creature or token".
    fn pay_with_a_token(&self, lands: &[Permanent]) -> Option<Opening> {
        let takes_tokens = self.chosen().any(|(action, chosen)| {
            action == CostAction::Sacrifice
                && matches!(chosen.filter, Filter::AnyOf(parts) if parts.contains(&Filter::Token))
        });
        if !takes_tokens {
            return None;
        }
        let (token, maker) = sacrifice_token(self.def, |token| {
            let face = token.front();
            face.types.contains(Types::ARTIFACT)
                && !face.types.contains(Types::CREATURE)
                && (face.abilities.iter()).all(|a| a.kind() != AbilityKind::Mana)
        })?;
        let mut out = self.board("pay with a token for", lands, Some(token))?;
        if let Some(maker) = maker {
            admit_fodder(&mut out, self.def, token, maker);
        }
        self.aim(&mut out).then_some(())?;
        out.stimuli.push(Stimulus::Try(self.activate()));
        Some(out)
    }

    /// One land too few, with everything else the ability asks for.
    fn one_mana_short(&self) -> Option<Opening> {
        let lands = one_short_lands(self.ability.cost().mana)?;
        if !self.hard_to_pay()
            || ability_combat_step(self.ability).is_some()
            || ability_spell_target_filter(self.ability).is_some()
            || self.begins_earlier()
            || self.another_is_offered(lands.len(), false)
            // The land it sacrifices would pay the mana that is missing.
            || self.fodders().iter().any(|p| makes_mana(p.card))
        {
            return None;
        }
        let fodder = self.fodders().first().copied();
        if self.ability.cost().does(CostAction::Tap) && makes_mana(self.def.name) {
            // XMage offers the activation as if the source could pay with its own {T}. Spend the
            // one mana left after the ability instead.
            let sources = spare_sources(self.ability.cost().mana)?;
            let mut out = self.board("spend one mana after the whole cost of", &sources, fodder)?;
            self.aim(&mut out).then_some(())?;
            admit_spare(&mut out, self.def, &sources);
            out.stimuli.push(Stimulus::Try(self.activate()));
            out.cast(self.def, P0, names::LEONIN_SCIMITAR);
            out.stimuli.push(Stimulus::Quiet);
            return Some(out);
        }
        let mut out = self.board("one mana short of the whole cost of", &lands, fodder)?;
        self.aim(&mut out).then_some(())?;
        self.assert_unavailable(&mut out);
        Some(out)
    }

    /// The source starts tapped, so an ability with {T} can't be activated. The openings that say
    /// so for a {T} alone have no board for a second part, a condition or an Aura to target.
    fn activate_while_tapped(&self) -> Option<Opening> {
        let targets_aura = self
            .ability
            .targets()
            .iter()
            .any(|t| only_an_aura(t.filter));
        let attacks = ability_combat_step(self.ability) == Some(TurnStep::DeclareAttackers);
        if !self.ability.cost().does(CostAction::Tap)
            || !(self.hard_to_pay() || targets_aura || attacks)
            || ability_spell_target_filter(self.ability).is_some()
            // It would untap before player 0's main phase.
            || self.begins_earlier()
        {
            return None;
        }
        let lands = self.lands()?;
        if self.another_is_offered(lands.len(), true) {
            return None;
        }
        let fodder = self.fodders().first().copied();
        let mut out = self.board("with the source tapped, cannot activate", &lands, fodder)?;
        if targets_aura {
            let aura = CARDS.get(names::HOLY_STRENGTH)?;
            let host = props::VANILLA.card;
            for land in lands_for_mana_spent(aura.front().cost, ManaCost::NONE)? {
                out.permanent(P0, land.card);
            }
            out.permanent(P0, host);
            out.cast(self.def, P0, aura.name);
            out.aim(P0, host);
        } else if attacks {
            // The opponent's one creature attacks, and the instant gives player 0 something to do.
            out.start = out.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
            out.start.setup.players[P1.index()].permanents = &[];
            out.permanent(P1, props::GREEN_CREATURE.card);
            out.hand(P0, props::REGENERATION.card);
            out.permanent(P0, names::PLAINS);
            out.stimuli.extend([
                Stimulus::PassUntil(LAST_TURN, TurnStep::DeclareAttackers),
                Stimulus::PassPriorityTo(P0),
            ]);
        } else if !self.aim(&mut out) {
            return None;
        }
        tap_source(&mut out, self.def);
        self.assert_unavailable(&mut out);
        Some(out)
    }

    fn assert_unavailable(&self, out: &mut Opening) {
        out.stimuli.extend([
            Stimulus::Try(ME.can_activate(source_name(self.def, self.place), false)),
            Stimulus::Keep,
        ]);
    }

    /// Whether the source has another activated ability that the board might offer. The assertion
    /// that an ability is not offered asks about every one of a permanent.
    fn another_is_offered(&self, lands: usize, tapped: bool) -> bool {
        self.face.abilities.iter().enumerate().any(|(i, other)| {
            i != usize::from(self.index)
                && other.kind() == AbilityKind::Activated
                && other.zones().contains(Zone::Battlefield)
                && !(tapped && other.cost().does(CostAction::Tap))
                && usize::from(other.cost().mana.mana_value()) <= lands
        })
    }

    /// The source of a mana ability starts tapped, with everything else its cost takes, and the
    /// spell its mana would pay for can't be cast. Wastes pay the generic mana, so no land makes
    /// a color the ability does.
    fn tap_for_mana_while_tapped(&self) -> Option<Opening> {
        let cost = self.ability.cost();
        let bare = *cost.parts() == [CostPart::TAP];
        let colors = self.ability.produces().colors;
        // A {T} with a generic price alone has an opening whose Plains pay the price, unless
        // the ability makes white and nothing else (`mana::late`).
        if !cost.does(CostAction::Tap)
            || cost.does(CostAction::Sacrifice)
            || self.ability.spend().is_some()
            || self.ability.condition().is_some()
            || self.begins_earlier()
            || (bare && (cost.mana.generic == 0 || colors != 1 << ManaColor::White.index()))
        {
            return None;
        }
        let colored = ManaCost {
            generic: 0,
            ..cost.mana
        };
        let color = ManaColor::ALL
            .into_iter()
            .take(5)
            .find(|c| colors & (1 << c.index()) != 0 && colored.symbols[c.index()] == 0)?;
        let mut lands = lands_for_mana_spent(colored, ManaCost::NONE)?;
        lands.extend(vec![
            Permanent::new(names::WASTES);
            usize::from(cost.mana.generic)
        ]);
        let another =
            |a: &&Ability| a.kind() == AbilityKind::Mana && !a.cost().does(CostAction::Tap);
        if self.face.abilities.iter().any(|a| another(&a)) {
            return None;
        }
        let spell = one_colored_spell(self.def, color)?;
        let mut out = self.board(
            "with the source tapped, cannot spend the mana of",
            &lands,
            None,
        )?;
        // The land gives player 0 something to do, so that they get priority to be asked at.
        out.start.setup.players[P0.index()].hand = Vec::leak(vec![spell, names::PLAINS]);
        out.admit(self.def, spell);
        tap_source(&mut out, self.def);
        out.stimuli = vec![
            Stimulus::Act(Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: spell,
                available: false,
            })),
            Stimulus::Keep,
        ];
        Some(out)
    }
}

fn makes_mana(card: &str) -> bool {
    CARDS.get(card).is_some_and(|c| {
        c.front()
            .abilities
            .iter()
            .any(|a| a.kind() == AbilityKind::Mana)
    })
}

/// Whether `filter` names Auras, which no starting position has.
fn only_an_aura(filter: Filter) -> bool {
    let mut named = false;
    filter.walk(&mut |node| {
        if let Node::Filter(Filter::SubtypeWord(word)) = node {
            named |= word.read(&Words::NONE) == Subtype::Aura;
        }
    });
    named
}

/// Whether [`meet`] can set up `condition`.
fn meets(condition: &Condition) -> bool {
    matches!(
        condition,
        Condition::Holds(
            Players::You,
            PlayerDesignation::CitysBlessing | PlayerDesignation::EnduringStory
        ) | Condition::Compare(
            Amount::Count(Objects::All {
                zone: Zone::Battlefield,
                ..
            }),
            Comparison::AtLeast,
            Amount::Fixed(1..=4),
        )
    )
}

/// Put on `board` what makes `condition` hold.
fn meet(
    def: &CardDef,
    condition: &Condition,
    board: &mut Vec<Permanent>,
    out: &mut Opening,
) -> Option<()> {
    match *condition {
        // Ascend on the source gives the blessing to a player with ten permanents.
        Condition::Holds(Players::You, PlayerDesignation::CitysBlessing) => {
            board.extend([Permanent::new(names::ISLAND).tapped(); 10]);
            Some(())
        }
        // Storied on the source gives an enduring story to a player with three artifacts.
        Condition::Holds(Players::You, PlayerDesignation::EnduringStory) => {
            out.admit(def, names::DARKSTEEL_CITADEL);
            board.extend([Permanent::new(names::DARKSTEEL_CITADEL).tapped(); 3]);
            Some(())
        }
        Condition::Compare(
            Amount::Count(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }),
            Comparison::AtLeast,
            Amount::Fixed(n),
        ) => {
            let counted = payment(def, *filter).first().copied()?;
            out.admit(def, counted.card);
            board.extend(std::iter::repeat_n(counted, usize::from(n)));
            Some(())
        }
        _ => None,
    }
}

/// An Aura's own ability, stopped on the stack. The effect of "Sacrifice this Aura: Return
/// enchanted creature to its owner's hand" puts the Aura into the graveyard whether or not its
/// cost did, and "Tap an untapped creature you control: Untap enchanted creature" can untap the
/// creature that paid.
fn aura_costs(def: &'static CardDef, openings: &mut Vec<Opening>) {
    let front = def.front();
    if !front.subtypes.read(&Words::NONE).contains(Subtype::Aura) || front.cost.x != 0 {
        return;
    }
    let host = props::VANILLA.card;
    for (i, ability) in front.abilities.iter().enumerate() {
        let sacrifices = ability
            .cost()
            .parts()
            .contains(&CostPart::This(CostAction::Sacrifice));
        let chooses = ability.cost().parts().iter().any(|part| {
            matches!(part, CostPart::Chosen(CostAction::Tap, chosen)
                if chosen.zone == Zone::Battlefield)
        });
        if ability.kind() != AbilityKind::Activated
            || !ability.zones().contains(Zone::Battlefield)
            || !ability.targets().is_empty()
            || ability.condition().is_some()
            || !(sacrifices || chooses)
        {
            continue;
        }
        let (Ok(index), Some(mut lands), Some(price)) = (
            u8::try_from(i),
            lands_for_mana_spent(front.cost, ManaCost::NONE),
            lands_for_mana_spent(ability.cost().mana, ManaCost::NONE),
        ) else {
            continue;
        };
        let mut out = Opening::new(
            def,
            Place::Hand,
            format!("attach and stop with ability {index} on the stack"),
        );
        lands.extend(price);
        lands.push(Permanent::new(host));
        out.fund(def, &lands);
        out.cast(def, P0, def.name);
        out.aim(P0, host);
        out.stimuli.extend([
            Stimulus::Try(Action::activate(P0, def.face_name(FaceIx::FRONT), index)),
            Stimulus::Hold,
        ]);
        openings.push(out);
    }
}
