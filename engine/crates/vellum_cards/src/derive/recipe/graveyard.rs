//! Scenario recipes and setups that satisfy graveyard conditions.

use vellum_card::{
    AbilityKind, Amount, CardDef, CastingOption, Castings, Comparison, Condition, FaceIx, Filter,
    LayerSpec, ManaCost, Modification, Node, ObjectAbility, Objects, Players, Subject, TargetKind,
    Trigger, TriggerEvent, Types,
};
use vellum_engine::{Seat, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};

use super::opening::{Opening, lands_for_mana_spent, matches};
use super::{Recipe, on};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, with_filter_partners};
use crate::{CARDS, names, props};

/// The recipes of a static ability's parts that give cards in a graveyard a way to be cast
/// from there: escape, retrace, mayhem and flashback; a way back to the hand: dredge; or an activated
/// ability.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other modification grants no way to cast"
)]
pub(super) fn graveyard_grants(layer: &LayerSpec) -> impl Iterator<Item = Recipe> {
    let affected = layer.affected;
    layer
        .modifications
        .iter()
        .filter_map(move |modification| match modification {
            Modification::GrantEscape => Some(Recipe::Escape),
            Modification::GrantRetrace => Some(Recipe::Retrace),
            Modification::GrantMayhem => Some(Recipe::Mayhem),
            Modification::GrantDredge(_) => Some(Recipe::Dredge),
            Modification::GrantFlashback { .. } => match affected {
                Objects::Everywhere(filter) => Some(Recipe::Flashback(filter)),
                _ => None,
            },
            Modification::GrantToCards(_) => match affected {
                Objects::Everywhere(filter) => Some(Recipe::GivenToCards(filter)),
                _ => None,
            },
            _ => None,
        })
}

pub(super) fn graveyard_recipe(condition: &Condition) -> Option<Recipe> {
    match condition {
        Condition::Compare(
            Amount::Distinct(
                quality @ (vellum_card::Quality::CardType | vellum_card::Quality::PermanentType),
                Objects::InZoneOf {
                    zone: Zone::Graveyard,
                    players: Players::You,
                    filter: Filter::Any,
                },
            ),
            Comparison::AtLeast,
            Amount::Fixed(count),
        ) => Some(Recipe::WithGraveyardTypes(
            *count,
            if *quality == vellum_card::Quality::PermanentType {
                Types::PERMANENT
            } else {
                Types(u16::MAX)
            },
        )),
        Condition::Compare(
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::You,
                filter,
            }),
            Comparison::AtLeast,
            Amount::Fixed(count),
        ) => Some(Recipe::WithGraveyardCards(*filter, *count)),
        _ => None,
    }
}

/// The opening of a recipe that uses what the source gives cards in a graveyard
/// ([`graveyard_grants`]), from the one `new` makes with a label.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other recipe uses no such grant"
)]
pub(super) fn granted(
    def: &CardDef,
    recipe: Recipe,
    new: impl Fn(&str) -> Opening,
) -> Option<Opening> {
    Some(match recipe {
        Recipe::Escape => new("cast a spell with granted escape").granted_escape(),
        Recipe::Retrace => new("cast a permanent card with granted retrace").granted_retrace(),
        Recipe::Mayhem => new("discard a card and cast it with granted mayhem").granted_mayhem(),
        Recipe::Dredge => new("draw with granted dredge").granted_dredge(def),
        Recipe::Flashback(of) => new("cast with granted flashback").granted_flashback(def, of)?,
        Recipe::GivenToCards(of) => {
            new("activate an ability given to a card").given_to_cards(def, of)?
        }
        _ => return None,
    })
}

/// `out`, in which `player` mills two cards the filter accepts together with Mental Note. None if
/// no prop or Island is such a card.
pub(super) fn mill_batch(
    def: &CardDef,
    player: Seat,
    filter: Filter,
    mut out: Opening,
) -> Option<Opening> {
    let candidates = props::ALL
        .iter()
        .map(|prop| prop.card)
        .chain([names::ISLAND]);
    let card = candidates
        .filter_map(|name| CARDS.get(name))
        .find(|card| card.name != def.name && matches(filter, card, player, Zone::Graveyard))?;
    let mut library = vec![card.name; 2];
    library.extend(&[names::ISLAND; 3]);
    if player == P1 {
        // The draw for the turn happens before this player's mill spell.
        library.insert(0, names::ISLAND);
    }
    out.start = out.start.library(player, Vec::leak(library));
    out.permanent(player, names::ISLAND);
    out.own_turn(player);
    out.cast(def, player, names::MENTAL_NOTE);
    Some(out)
}

impl Opening {
    /// P0 casts a sorcery from their graveyard with the escape the source grants, exiling
    /// three other cards there.
    fn granted_escape(mut self) -> Self {
        let card = props::SORCERY.card;
        self.start.setup.players[P0.index()].hand = &[names::PLAINS];
        self.start.setup.players[P0.index()].graveyard =
            Vec::leak(vec![card, names::PLAINS, names::ISLAND, names::MOUNTAIN]);
        self.stimuli.push(Stimulus::Try(Action::Cast {
            player: P0,
            card,
            face: FaceIx::FRONT,
            costs: Castings::ESCAPE,
        }));
        self
    }

    /// P0 casts a creature card from their graveyard with the retrace the source grants,
    /// discarding the land card in their hand.
    fn granted_retrace(mut self) -> Self {
        let card = props::VANILLA.card;
        self.start.setup.players[P0.index()].hand = &[names::ISLAND];
        self.start.setup.players[P0.index()].graveyard = Vec::leak(vec![card]);
        self.stimuli.push(Stimulus::Try(Action::Cast {
            player: P0,
            card,
            face: FaceIx::FRONT,
            costs: Castings::NONE.with_retrace(),
        }));
        self
    }

    /// P0 draws with Twisted Image on their own turn, with a land card in their graveyard that
    /// may return to their hand instead.
    fn granted_dredge(mut self, def: &CardDef) -> Self {
        self.start.setup.players[P0.index()].graveyard = &[names::ISLAND];
        self.own_turn(P0);
        self.cast(def, P0, names::TWISTED_IMAGE);
        self.aim(P0, props::FLIER.card);
        self
    }

    /// P0 discards their hand with One with Nothing, then casts a creature card of it from the
    /// graveyard with the mayhem the source grants.
    fn granted_mayhem(mut self) -> Self {
        let card = props::VANILLA.card;
        let setup = &mut self.start.setup.players[P0.index()];
        setup.hand = Vec::leak(vec![names::ONE_WITH_NOTHING, card]);
        self.start.interaction =
            Vec::leak([self.start.interaction, &[names::ONE_WITH_NOTHING]].concat());
        self.stimuli.extend([
            Stimulus::Try(Action::cast(P0, names::ONE_WITH_NOTHING)),
            Stimulus::Try(Action::Resolve),
            Stimulus::Try(Action::Cast {
                player: P0,
                card,
                face: FaceIx::FRONT,
                costs: Castings::GRANTED_MAYHEM,
            }),
        ]);
        self
    }

    /// P0 casts from their graveyard an instant or sorcery card that `filter` accepts and that
    /// has no target, with the flashback the source grants it: one of the props if any will do.
    fn granted_flashback(mut self, def: &CardDef, filter: Filter) -> Option<Self> {
        let castable = |def: &CardDef| {
            let front = def.front();
            def.faces.len() == 1
                && front.types.intersects(Types::INSTANT.union(Types::SORCERY))
                && front.casting.is_empty()
                && front.abilities.iter().all(|a| a.targets().is_empty())
                && matches(filter, def, P0, Zone::Graveyard)
        };
        let props = props::ALL.iter().filter_map(|prop| CARDS.get(prop.card));
        let card = props
            .chain(crate::derive::partner_cards().iter().copied())
            .find(|def| castable(def))?
            .name;
        self.admit(def, card);
        self.start.setup.players[P0.index()].graveyard = Vec::leak(vec![card]);
        self.stimuli
            .push(Stimulus::CastFrom(P0, card, Zone::Graveyard));
        Some(self)
    }

    /// P0 activates, on their own turn, the ability the source gives a card in their graveyard that
    /// `filter` accepts, and then lets the turn end.
    fn given_to_cards(mut self, def: &CardDef, filter: Filter) -> Option<Self> {
        let card = (props::ALL.iter().filter_map(|prop| CARDS.get(prop.card)))
            .find(|card| card.name != def.name && matches(filter, card, P0, Zone::Graveyard))?
            .name;
        self.start.setup.players[P0.index()].graveyard = Vec::leak(vec![card]);
        self.stimuli.extend([
            Stimulus::Try(Action::Activate {
                player: P0,
                card,
                ability: ObjectAbility::CardGrant(0),
            }),
            Stimulus::Keep,
        ]);
        Some(self)
    }

    /// Add props of different types until the controller's graveyard meets the threshold.
    pub(super) fn graveyard_types(&mut self, def: &CardDef, count: u8, among: Types) -> bool {
        let counted = |types: Types| Types(types.0 & among.0).0.count_ones();
        let mut graveyard = self.start.setup.players[P0.index()].graveyard.to_vec();
        let mut types = graveyard
            .iter()
            .filter_map(|card| CARDS.get(card))
            .fold(Types::NONE, |types, card| types.union(card.front().types));
        for card in props::ALL.iter().filter_map(|prop| CARDS.get(prop.card)) {
            if counted(types) >= u32::from(count) {
                break;
            }
            let added = card.front().types;
            if card.name != def.name && counted(types.union(added)) > counted(types) {
                types = types.union(added);
                graveyard.push(card.name);
            }
        }
        if counted(types) < u32::from(count) {
            return false;
        }
        self.start.setup.players[P0.index()].graveyard = Vec::leak(graveyard);
        true
    }

    /// Put enough qualifying cards in the controller's graveyard for a count threshold.
    pub(super) fn graveyard_cards(
        &mut self,
        def: &CardDef,
        filter: Filter,
        count: u8,
    ) -> Option<()> {
        let eligible = |card: &CardDef| matches(filter, card, P0, Zone::Graveyard);
        let graveyard = self.start.setup.players[P0.index()].graveyard;
        let have = graveyard
            .iter()
            .filter_map(|name| CARDS.get(name))
            .filter(|card| eligible(card))
            .count();
        let missing = usize::from(count).saturating_sub(have);
        if missing != 0 {
            let card = props::ALL
                .iter()
                .filter_map(|prop| CARDS.get(prop.card))
                .find(|card| card.name != def.name && eligible(card))?;
            let mut graveyard = graveyard.to_vec();
            graveyard.resize(graveyard.len() + missing, card.name);
            self.start.setup.players[P0.index()].graveyard = Vec::leak(graveyard);
        }
        Some(())
    }

    /// Add one qualifying card for each count-at-least-one check of your graveyard.
    pub(super) fn dig_graveyard(&mut self, def: &CardDef, condition: &Condition) -> Option<()> {
        let checks = match condition {
            Condition::All(checks) => *checks,
            check => std::slice::from_ref(check),
        };
        let setup = &mut self.start.setup.players[P0.index()];
        let mut graveyard = setup.graveyard.to_vec();
        for check in checks {
            let Condition::Compare(Amount::Count(objects), Comparison::AtLeast, Amount::Fixed(1)) =
                *check
            else {
                return None;
            };
            let (Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::You,
                filter,
            }
            | Objects::Matching(
                Objects::InZoneOf {
                    zone: Zone::Graveyard,
                    players: Players::You,
                    filter: Filter::Any,
                },
                filter,
            )) = *objects
            else {
                return None;
            };
            let eligible = |card: &CardDef| matches(filter, card, P0, Zone::Graveyard);
            if !graveyard
                .iter()
                .filter_map(|name| CARDS.get(name))
                .any(eligible)
            {
                let card = props::ALL
                    .iter()
                    .filter_map(|prop| CARDS.get(prop.card))
                    .find(|card| card.name != def.name && eligible(card))?;
                graveyard.push(card.name);
            }
        }
        if graveyard.len() == setup.graveyard.len() {
            return None;
        }
        setup.graveyard = Vec::leak(graveyard);
        Some(())
    }
}

/// The start with a card in a graveyard for each graveyard card that a triggered ability of
/// `def` targets and that an opening from `place` can fire: an ability that triggers when the
/// card itself enters, from its hand, where the openings cast it; any other ability of a face,
/// from the battlefield. The ordinary starts leave the graveyards bare, so such an ability
/// never had a target, nor a choice of whether to use it, and nothing showed whose graveyard
/// or which card it reads. `None` when no such target is missing.
pub(in crate::derive) fn with_trigger_graveyard_targets(
    def: &'static CardDef,
    place: Place,
    start: &Scenario,
) -> Option<Scenario> {
    let entering = |trigger: &Trigger| {
        trigger.event == TriggerEvent::Enters && matches!(trigger.subject, Subject::This)
    };
    let abilities = match place {
        Place::Hand => def.front().abilities,
        Place::Battlefield(face) => def.face(face).abilities,
        Place::Graveyard | Place::Exile | Place::Mana(..) => return None,
    };
    let mut out = Opening {
        label: String::new(),
        start: *start,
        place,
        stimuli: Vec::new(),
    };
    let mut added = false;
    for ability in abilities {
        let Some(trigger) = ability.trigger() else {
            continue;
        };
        if ability.kind() != AbilityKind::Triggered
            || trigger.delayed
            || entering(trigger) != matches!(place, Place::Hand)
        {
            continue;
        }
        for target in ability.targets() {
            if target.kind == TargetKind::GraveyardCard {
                added |= out.graveyard_target(def, target.filter);
            }
        }
    }
    added.then_some(out.start)
}

/// Try each of the origin zones the trigger allows.
pub(super) fn from_zones(
    event: Trigger,
    zones: vellum_card::ZoneSet,
    filter: Filter,
) -> Vec<Recipe> {
    zones
        .iter()
        .flat_map(|zone| graveyard(event, Some(zone), filter))
        .collect()
}

/// A graveyard arrival can follow a permanent dying, a discard, or a batch of cards milled.
pub(super) fn graveyard(event: Trigger, from: Option<Zone>, filter: Filter) -> Vec<Recipe> {
    match from {
        None | Some(Zone::Battlefield) if matches!(event.subject, Subject::This) => {
            vec![Recipe::RemoveSource, Recipe::Destroy(P1)]
        }
        None if event.batched => {
            let mut recipes = on(event, |player| Recipe::Discard(player, filter));
            recipes.extend(on(event, |player| Recipe::MillBatch(player, filter)));
            recipes
        }
        Some(Zone::Library) if event.batched => {
            on(event, |player| Recipe::MillBatch(player, filter))
        }
        None | Some(Zone::Hand) => on(event, |player| Recipe::Discard(player, filter)),
        Some(_) => Vec::new(),
    }
}

/// Openings that exercise graveyard casting options (`Flashback` and `Escape`) with exact
/// mana (including costs above the default 10 lands) and any required combat, graveyard or
/// filtered-permanent targets.
pub(in crate::derive) fn graveyard_casting_option_openings(def: &'static CardDef) -> Vec<Opening> {
    let front = def.front();
    let mut openings = Vec::new();
    for (option_ix, option) in front.casting.iter().enumerate() {
        let Ok(option_ix) = u8::try_from(option_ix) else {
            continue;
        };
        let (cost, is_escape) = match *option {
            CastingOption::Flashback { cost, .. } | CastingOption::FlashbackMinX { cost, .. } => {
                (cost, false)
            }
            CastingOption::Escape { cost, .. } => (cost, true),
            _ => continue,
        };
        let fixed = ManaCost { x: 0, ..cost };
        let Some(lands) = lands_for_mana_spent(fixed, ManaCost::NONE) else {
            continue;
        };
        let mut out = Opening::new(
            def,
            Place::Graveyard,
            format!("cast graveyard option {option_ix}"),
        );
        out.fund(def, &lands);
        if is_escape {
            let setup = &mut out.start.setup.players[P0.index()];
            let mut gy = setup.graveyard.to_vec();
            for filler in [
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                names::MOUNTAIN,
                names::FOREST,
            ] {
                if gy.len() >= 8 {
                    break;
                }
                gy.push(filler);
            }
            setup.graveyard = Vec::leak(gy);
        }
        let mut combat_step = None;
        if let Some(spell) = front.spell_ability() {
            let (mut attacking, mut blocking) = (false, false);
            for target in spell.targets() {
                if target.kind == TargetKind::GraveyardCard {
                    out.graveyard_target(def, target.filter);
                }
                if matches!(
                    target.kind,
                    TargetKind::Permanent | TargetKind::PermanentOrPlayer
                ) && target.filter != Filter::Any
                    && let Some(partnered) = with_filter_partners(def, Place::Graveyard, &out.start)
                {
                    out.start = partnered;
                }
                target.filter.walk(&mut |node| match node {
                    Node::Filter(Filter::Attacking) => attacking = true,
                    Node::Filter(Filter::Blocking | Filter::Blocked | Filter::InCombatWith(..)) => {
                        blocking = true;
                    }
                    _ => {}
                });
            }
            if attacking {
                combat_step = Some(TurnStep::DeclareAttackers);
            } else if blocking {
                combat_step = Some(TurnStep::DeclareBlockers);
            }
        }
        let action = Action::Cast {
            player: P0,
            card: def.name,
            face: FaceIx::FRONT,
            costs: Castings::only(option_ix),
        };
        if let Some(step) = combat_step {
            out.start = out.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
            out.stimuli = vec![
                Stimulus::PassUntil(LAST_TURN, step),
                Stimulus::PassPriorityTo(P0),
                Stimulus::Try(action),
            ];
        } else {
            out.stimuli.push(Stimulus::Try(action));
        }
        openings.push(out);
    }
    openings
}
