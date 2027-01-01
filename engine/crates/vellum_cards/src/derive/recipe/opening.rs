//! Setup and legal game actions for each event recipe.

pub(super) use partner::matching_partners;
pub(in crate::derive) use partner::{cast_partner, needs_no_target, unaimed_partner};
use vellum_card::{
    Behavior, CardDef, CastingOption, Castings, CounterEffect, DamageTaker, Effect, FaceIx, Filter,
    Seat, Subject, Trigger, Types,
};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::ME;

use super::{CombatAction, Recipe, on, players};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN, preamble, printed, start};
use crate::{CARDS, names, props, scenario_names};

mod chapters;
mod damager;
pub(super) mod foretell;
pub(super) mod madness;
mod mana;
mod mana_control;
mod partner;
mod unblocked;

pub(in crate::derive) use mana::lands_for_mana_spent;

pub(in crate::derive) use foretell::given_foretell_openings;
pub(in crate::derive) use mana::{
    colorless_ability_spender, commander_mana, last_mana_openings, late_mana_openings,
    make_token_beside, mana_payment, one_colored_spell, priced_mana_openings, product_openings,
    restricted_card, spent_kind_openings, spent_mana_openings, tapped_sacrifice_openings,
    token_activation_openings,
};
pub(super) use unblocked::ninjutsu_opening;
pub(in crate::derive) use unblocked::unblocked_return_openings;

pub(in crate::derive) struct Opening {
    pub(in crate::derive) label: String,
    pub(in crate::derive) start: Scenario,
    pub(in crate::derive) place: Place,
    pub(in crate::derive) stimuli: Vec<Stimulus>,
}

impl Opening {
    pub(in crate::derive) fn new(
        def: &'static CardDef,
        place: Place,
        label: impl Into<String>,
    ) -> Self {
        Self {
            label: format!("{} {}", label.into(), place.words()),
            start: start(def, place, None),
            place,
            stimuli: preamble(def, place),
        }
    }

    pub(in crate::derive) fn hand(&mut self, player: Seat, card: &'static str) {
        let setup = &mut self.start.setup.players[player.index()];
        if !setup.hand.contains(&card) {
            setup.hand = Vec::leak([setup.hand, &[card]].concat());
        }
    }

    pub(in crate::derive) fn graveyard_target(&mut self, def: &CardDef, filter: Filter) -> bool {
        let eligible = |name: &str, player| {
            CARDS
                .get(name)
                .is_some_and(|card| matches(filter, card, player, Zone::Graveyard))
        };
        let players = &mut self.start.setup.players;
        if [Seat::P0, Seat::P1].into_iter().any(|player| {
            players[player.index()]
                .graveyard
                .iter()
                .any(|card| eligible(card, player))
        }) {
            return false;
        }
        if let Some((player, name)) =
            crate::derive::position::partners::pick_graveyard_target(def, filter)
        {
            let setup = &mut players[player.index()];
            setup.graveyard = Vec::leak([setup.graveyard, &[name]].concat());
            self.admit(def, name);
            return true;
        }
        false
    }

    pub(in crate::derive) fn permanent(&mut self, player: Seat, card: &'static str) {
        let setup = &mut self.start.setup.players[player.index()];
        setup.permanents = Vec::leak([setup.permanents, &[Permanent::new(card)]].concat());
    }

    pub(in crate::derive) fn admit(&mut self, def: &CardDef, card: &'static str) {
        if card != def.name && !scenario_names::is_shared(card) {
            self.start.interaction = Vec::leak([self.start.interaction, &[card]].concat());
        }
    }

    pub(in crate::derive) fn own_turn(&mut self, player: Seat) {
        if player == P1 {
            self.stimuli
                .push(Stimulus::PassUntil(LAST_TURN, TurnStep::PrecombatMain));
        }
    }

    pub(in crate::derive) fn cast(&mut self, def: &CardDef, player: Seat, card: &'static str) {
        self.hand(player, card);
        self.admit(def, card);
        self.stimuli.push(Stimulus::Try(Action::cast(player, card)));
    }

    pub(in crate::derive) fn aim(&mut self, player: Seat, card: &'static str) {
        self.stimuli.push(Stimulus::Aim(Action::choose(
            player,
            DecisionKind::Target,
            card,
        )));
    }
}

/// Match printed characteristics in the zone where the planned event will happen. The engine
/// still makes the real trigger and replacement checks after continuous effects.
pub(in crate::derive) fn matches(filter: Filter, def: &CardDef, owner: Seat, zone: Zone) -> bool {
    match filter {
        Filter::Whose(whose) | Filter::Owned(whose) => players(*whose).contains(&owner),
        Filter::Not(inner) => !matches(*inner, def, owner, zone),
        Filter::All(filters) => filters.iter().all(|&f| matches(f, def, owner, zone)),
        Filter::AnyOf(filters) => filters.iter().any(|&f| matches(f, def, owner, zone)),
        part => printed(part, Permanent::new(def.name), def.front(), zone).unwrap_or(false),
    }
}

/// The recipes of a trigger on being dealt damage: noncombat damage from Lightning Bolt, and
/// combat damage, in which two creatures that block one, or two unblocked attackers, deal
/// their damage at once.
pub(super) fn dealt_damage(event: Trigger, to: DamageTaker) -> Vec<Recipe> {
    use DamageTaker as To;
    let other = |player: Seat| if player == P0 { P1 } else { P0 };
    match (to, event.subject) {
        (
            To::Permanent | To::PermanentBySource | To::PermanentByMatching(_),
            Subject::This | Subject::AttachedTo,
        ) => vec![
            Recipe::BoltSource,
            Recipe::AttackIntoBlockers,
            Recipe::Attack(P1),
        ],
        (To::Permanent | To::PermanentBySource | To::PermanentByMatching(_), _) => {
            vec![
                Recipe::DamageCreature,
                Recipe::Attack(P0),
                Recipe::Attack(P1),
            ]
        }
        (
            To::Player
            | To::PlayerBySource
            | To::PlayerOrPermanentBySource
            | To::PlayersByController
            | To::PlayerOrPlaneswalker,
            _,
        ) => {
            let mut recipes = on(event, |player| Recipe::Attack(other(player)));
            if players(event.whose).contains(&P1) {
                recipes.push(Recipe::DamagePlayer);
            }
            recipes
        }
    }
}

pub(in crate::derive) fn source_name(def: &CardDef, place: Place) -> &'static str {
    match place {
        Place::Battlefield(face) => def.face_name(face),
        _ => def.name,
    }
}

pub(in crate::derive) fn open_recipe(
    def: &'static CardDef,
    place: Place,
    recipe: Recipe,
) -> Option<Opening> {
    let new = |label: &str| Opening::new(def, place, label);
    let source = source_name(def, place);
    let out = match recipe {
        // Existing openings already play the source from each zone where the engine offers it.
        Recipe::PlaySource => return None,
        Recipe::PayWithLinkedMana => {
            // The base hand has a white nonartifact spell to exile. The artifact costs
            // {W}, which the Island cannot pay for.
            const LANDS: &[Permanent] = &[Permanent::new(names::ISLAND)];
            let mut out = new("pay for a spell with mana from a linked card");
            out.start.setup.players[P0.index()].permanents = LANDS;
            out.cast(def, P0, source);
            out.cast(def, P0, props::ARTIFACT.card);
            out
        }
        Recipe::TapLandForMana(filter, minimum) => {
            return mana::threshold_replacement(def, place, filter, minimum);
        }
        Recipe::Chapter(chapter) => return chapters::chapter_opening(def, place, chapter),
        Recipe::ClassLevel(level) => return super::designation::reach_level(def, place, level),
        Recipe::ActivateWithGraveyardTarget(index, filter) => {
            let mut out = new("activate with another graveyard target");
            if !out.graveyard_target(def, filter) {
                return None;
            }
            out.stimuli
                .push(Stimulus::Try(Action::activate(P0, source, index)));
            out
        }
        Recipe::WithGraveyardTypes(count, among) => {
            let mut out = new("go to combat with enough card types in the graveyard");
            if !out.graveyard_types(def, count, among) {
                return None;
            }
            out.stimuli.extend([
                Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
                Stimulus::Keep,
            ]);
            out
        }
        Recipe::WithGraveyardCards(filter, count) => {
            let mut out = new("go to combat with enough matching cards in the graveyard");
            out.graveyard_cards(def, filter, count)?;
            out.stimuli.extend([
                Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
                Stimulus::Keep,
            ]);
            out
        }
        Recipe::DigWithGraveyard(condition) => {
            let mut out = new("dig with the required cards in your graveyard");
            out.dig_graveyard(def, condition)?;
            out.cast(def, P0, source);
            out
        }
        Recipe::TargetAttacker {
            attacker,
            action,
            step,
            through_damage,
        } => {
            let after_damage = step == TurnStep::PostcombatMain;
            let (turn, label) = if after_damage {
                (TURN, damager::label(def, action))
            } else if let CombatAction::CastWith(_) = action {
                (TURN, "cast with an unblocked attacker")
            } else if step == TurnStep::BeginningOfCombat {
                (TURN, "cast at the beginning of combat")
            } else if attacker == P0 {
                (TURN, "target an attacker on your turn")
            } else {
                (LAST_TURN, "target an attacker on the opponent's turn")
            };
            let mut out = new(label);
            // The opponent already starts with creatures. Give the source's controller
            // one too, then let the walk explore the attacker choices.
            if after_damage {
                let card = damager::card(def, action)?;
                out.permanent(P0, card);
                out.admit(def, card);
            } else if attacker == P0 {
                out.permanent(P0, props::VANILLA.card);
            }
            let action = match action {
                CombatAction::Cast => Action::cast(P0, source),
                CombatAction::Activate(index) => Action::activate(P0, source, index),
                CombatAction::CastWith(index) => Action::Cast {
                    player: P0,
                    card: source,
                    face: vellum_engine::card::FaceIx::FRONT,
                    costs: vellum_engine::card::Castings::only(index),
                },
            };
            out.stimuli.extend([
                Stimulus::PassUntil(turn, step),
                Stimulus::PassPriorityTo(P0),
                Stimulus::Try(action),
            ]);
            if through_damage {
                out.stimuli.extend([
                    Stimulus::PassUntil(turn, TurnStep::EndOfCombat),
                    Stimulus::Keep,
                ]);
            }
            out
        }
        Recipe::Attack(_) | Recipe::AttackWithout(_) => {
            let player = match recipe {
                Recipe::Attack(player) => player,
                _ => P0,
            };
            let mut out = new(if player == P0 {
                "attack with your creatures"
            } else {
                "face an opponent attack"
            });
            if player == P0 && !def.front().types.contains(Types::CREATURE) {
                out.permanent(P0, props::VANILLA.card);
            }
            if player == P1 && !crate::derive::witness::blocks_only_flying(def) {
                // One untapped ground attacker can be blocked by a ground creature.
                let setup = &mut out.start.setup.players[P1.index()];
                setup.permanents = Vec::leak(
                    setup
                        .permanents
                        .iter()
                        .copied()
                        .filter(|p| p.card != props::FLIER.card)
                        .collect(),
                );
            }
            if let Recipe::AttackWithout(filter) = recipe {
                let setup = &mut out.start.setup.players[P1.index()];
                setup.permanents = Vec::leak(
                    setup
                        .permanents
                        .iter()
                        .copied()
                        .filter(|p| {
                            CARDS
                                .get(p.card)
                                .is_none_or(|def| !matches(filter, def, P1, Zone::Battlefield))
                        })
                        .collect(),
                );
                out.permanent(P0, props::FLIER.card);
            }
            out.stimuli.push(Stimulus::PassUntil(
                if player == P0 { TURN } else { LAST_TURN },
                TurnStep::EndOfCombat,
            ));
            out.stimuli.push(Stimulus::Keep);
            out
        }
        Recipe::AttackIntoBlockers => {
            let mut out = new("attack into two blockers");
            // Two names the opponent's usual board has none of, as both oracles' scripts
            // name a blocker by its card and would find the tapped creature already there.
            out.permanent(P1, props::GREEN_CREATURE.card);
            out.permanent(P1, props::GREEN_WHITE_CREATURE.card);
            out.stimuli
                .push(Stimulus::PassUntil(TURN, TurnStep::EndOfCombat));
            out.stimuli.push(Stimulus::Keep);
            out
        }
        Recipe::UpkeepWithLastCounter(kind) => {
            let mut out = new("begin your turn with the source's last counter");
            out.start = out.start.at(TURN - 1, P1, TurnStep::End);
            let setup = &mut out.start.setup.players[P0.index()];
            let mut permanents = setup.permanents.to_vec();
            let permanent = permanents.iter_mut().find(|p| p.card == def.name)?;
            *permanent = permanent.counters(kind, 1);
            setup.permanents = Vec::leak(permanents);
            out.stimuli
                .extend([Stimulus::PassUntil(TURN, TurnStep::Draw), Stimulus::Keep]);
            out
        }
        Recipe::Step(player, step) => {
            let mut out = new("wait for a step");
            out.stimuli.push(Stimulus::PassUntil(
                if player == P0 { TURN } else { LAST_TURN },
                step,
            ));
            out
        }
        Recipe::BeginTurnWithTappedSource | Recipe::BeginOpponentsTurnWithTappedSource => {
            let mine = matches!(recipe, Recipe::BeginTurnWithTappedSource);
            let mut out = new(if mine {
                "begin your turn with the source tapped"
            } else {
                "begin the opponent's turn with the source tapped"
            });
            let begun = if mine { TURN } else { TURN + 1 };
            out.start = (out.start).at(begun - 1, if mine { P1 } else { P0 }, TurnStep::End);
            let setup = &mut out.start.setup.players[P0.index()];
            let mut permanents = setup.permanents.to_vec();
            let permanent = permanents.iter_mut().find(|p| p.card == def.name)?;
            *permanent = permanent.tapped();
            setup.permanents = Vec::leak(permanents);
            out.stimuli
                .extend([Stimulus::PassUntil(begun, TurnStep::Upkeep), Stimulus::Keep]);
            out
        }
        Recipe::Cast(player, filter, zone, count) => {
            let card = cast_partner(def, player, filter, zone)?;
            let mut out = if count == 1 {
                new("cast a matching spell")
            } else {
                Opening::new(def, place, format!("cast {count} spells"))
            };
            out.own_turn(player);
            out.cast(def, player, card);
            let cost = CARDS.get(card)?.front().cost;
            if count > 1 {
                let copies = usize::from(count - 1);
                let setup = &mut out.start.setup.players[player.index()];
                let mut hand = setup.hand.to_vec();
                hand.extend(std::iter::repeat_n(card, copies));
                setup.hand = hand.leak();
                out.stimuli.extend(std::iter::repeat_n(
                    Stimulus::Try(Action::cast(player, card)),
                    copies,
                ));
                for _ in 0..usize::from(cost.generic) * copies {
                    out.permanent(player, names::ISLAND);
                }
            }
            for (land, symbols) in [
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                names::MOUNTAIN,
                names::FOREST,
                names::WASTES,
            ]
            .into_iter()
            .zip(cost.symbols)
            {
                for _ in 0..u16::from(count) * u16::from(symbols) {
                    out.permanent(player, land);
                }
            }
            if player == P1 {
                out.permanent(player, names::ISLAND);
                out.permanent(player, names::ISLAND);
            }
            out
        }
        Recipe::CastWithManaValueLimit => {
            let mut out = Opening::new(def, place, "cast with more mana than lands");
            out.own_turn(P1);
            out.permanent(P1, names::MANA_CRYPT);
            out.admit(def, names::MANA_CRYPT);
            // The artifact's two X symbols make its mana value grow faster than X.
            out.cast(def, P1, names::CHALICE_OF_THE_VOID);
            out
        }
        Recipe::CastBesideParityBan(player, card) => {
            let caster = if player == P0 {
                ""
            } else {
                "have the opponent "
            };
            let label = format!("{caster}cast {card} beside a ban on odd or even mana values");
            let mut out = Opening::new(def, place, label);
            out.own_turn(player);
            for land in [names::ISLAND, names::SWAMP, names::SWAMP] {
                out.permanent(player, land);
            }
            out.cast(def, player, card);
            out
        }
        Recipe::CastAfterNaming {
            player,
            extra,
            named,
        } => {
            let card = props::VANILLA.card;
            let chosen = if named { card } else { props::FLIER.card };
            let spell = if named {
                "the chosen spell"
            } else {
                "a spell with another name"
            };
            let cast = if player == P0 {
                "cast"
            } else {
                "have the opponent cast"
            };
            let mut out = Opening::new(def, place, format!("{cast} {spell}"));
            out.cast(def, P0, source);
            out.stimuli.push(Stimulus::Act(ME.names(chosen)));
            out.own_turn(player);
            out.cast(def, player, card);
            for _ in 0..extra {
                out.permanent(player, names::ISLAND);
            }
            out
        }
        Recipe::PlayLand(player, filter) => {
            let land = [
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                names::MOUNTAIN,
                names::FOREST,
            ]
            .into_iter()
            .filter(|&land| land != def.name)
            .find(|land| {
                CARDS
                    .get(land)
                    .is_some_and(|land| matches(filter, land, player, Zone::Battlefield))
            })?;
            let mut out = new("play a land");
            out.own_turn(player);
            out.hand(player, land);
            out.stimuli
                .push(Stimulus::Try(Action::PlayLand { player, card: land }));
            out
        }
        Recipe::Draw(player)
        | Recipe::DrawFromShortLibrary(player)
        | Recipe::DrawWithSmallHand(player, _) => {
            let mut out = new("draw outside the draw step");
            out.own_turn(player);
            if let Recipe::DrawWithSmallHand(_, count) = recipe {
                let hand = &mut out.start.setup.players[P0.index()].hand;
                if hand.len() <= usize::from(count) {
                    return None;
                }
                *hand = &hand[..usize::from(count)];
                out.label.push_str(" with a small hand");
            }
            if matches!(recipe, Recipe::DrawFromShortLibrary(_)) {
                out.start.setup.players[player.index()].library = &[names::ISLAND];
                out.cast(def, player, names::THIRST_FOR_DISCOVERY);
            } else {
                out.cast(def, player, names::TWISTED_IMAGE);
                out.aim(player, props::FLIER.card);
            }
            out
        }
        Recipe::MillBatch(player, filter) => {
            super::graveyard::mill_batch(def, player, filter, new("mill matching cards together"))?
        }
        Recipe::DiscardedByOpponent => {
            let mut out = new("have an opponent's spell discard cards");
            out.own_turn(P1);
            out.cast(def, P1, names::MIND_ROT);
            out
        }
        Recipe::Discard(player, filter) => {
            let mut out = new("draw and discard");
            let partner = names::JACE_VRYNS_PRODIGY;
            if partner == def.name {
                return None;
            }
            // Looting once gives the discard trigger one object to act on, even
            // when the player has several cards they could discard.
            out.permanent(player, partner);
            out.admit(def, partner);
            if let Some(card) = cast_partner(def, player, filter, Zone::Hand) {
                out.hand(player, card);
                out.admit(def, card);
            }
            out.own_turn(player);
            out.stimuli
                .push(Stimulus::Try(Action::activate(player, partner, 0)));
            out
        }
        Recipe::GainLife(recipient) => {
            let player = if recipient == P0 { P1 } else { P0 };
            let mut out = new("gain life");
            if recipient == P0 && !def.front().types.contains(Types::CREATURE) {
                out.permanent(P0, props::VANILLA.card);
            }
            out.own_turn(player);
            out.cast(def, player, props::SORCERY.card);
            out
        }
        // Oust moves their vanilla creature (never a second: scripts name it) and gives 3 life.
        Recipe::GainLifeBeside(recipient) => {
            let player = if recipient == P0 { P1 } else { P0 };
            let mut out = new("gain life beside the source");
            let theirs = out.start.setup.players[recipient.index()].permanents;
            if theirs.iter().all(|p| p.card != props::VANILLA.card) {
                out.permanent(recipient, props::VANILLA.card);
            }
            out.own_turn(player);
            out.cast(def, player, props::SORCERY.card);
            out.aim(player, props::VANILLA.card);
            out
        }
        Recipe::FullyUnlockRoom(player) => {
            let room = names::GRAND_ENTRYWAY_ELEGANT_ROTUNDA;
            let mut out = new("unlock the second door of a Room");
            if def.name != room {
                out.start.interaction = Vec::leak([out.start.interaction, &[room]].concat());
            }
            let permanents = &mut out.start.setup.players[player.index()].permanents;
            let mut beside = permanents.to_vec();
            beside.push(Permanent::new(room).doors(false, true));
            beside.extend([Permanent::new(names::PLAINS); 2]);
            *permanents = Vec::leak(beside);
            out.own_turn(player);
            out.stimuli.push(Stimulus::Try(Action::Unlock {
                player,
                card: room,
                door: "Grand Entryway",
            }));
            out
        }
        Recipe::LoseLife(player, threshold) => {
            let mut out = new("lose life by paying for a land");
            out.start.setup.players[player.index()].life = i16::from(threshold) + 1;
            out.own_turn(player);
            out.hand(player, props::REMOVAL.card);
            out.stimuli.push(Stimulus::Try(Action::PlayLand {
                player,
                card: props::REMOVAL.card,
            }));
            out
        }
        Recipe::Escape
        | Recipe::Retrace
        | Recipe::Mayhem
        | Recipe::Dredge
        | Recipe::Flashback(_)
        | Recipe::GivenToCards(_) => super::graveyard::granted(def, recipe, |label| new(label))?,
        Recipe::PermitFromGraveyard(ability) => super::permits::from_graveyard(def, place, ability),
        Recipe::PermitFromExile => super::permits::from_exile(def, place, false),
        Recipe::PermitFromExileNextTurn => super::permits::from_exile(def, place, true),
        Recipe::CastPlaneswalker => {
            let mut out = new("cast a planeswalker");
            for _ in 0..4 {
                out.permanent(P0, names::ISLAND);
            }
            out.cast(def, P0, props::PLANESWALKER.card);
            out
        }
        Recipe::EnchantThenAttack(whose) => super::attached_bans::enchant_then_attack(def, whose)?,
        Recipe::ActivateReduced { attach } => {
            super::ability_costs::activate_reduced(def, place, attach)
        }
        Recipe::ExileCreature => {
            let mut out = new("exile a creature");
            out.cast(def, P0, props::ARTIFACT.card);
            out.aim(P0, props::VANILLA.card);
            out
        }
        Recipe::LethalDamage => {
            let mut out = new("deal lethal damage to the controller");
            out.start.setup.players[P0.index()].life = 2;
            out.cast(def, P0, names::LIGHTNING_BOLT);
            out.stimuli.push(Stimulus::Aim(Action::answer(
                P0,
                DecisionKind::Target,
                vellum_scenario::Pick::Player { player: P0 },
            )));
            out
        }
        Recipe::DamageCreature | Recipe::DamagePlayer => {
            let mut out = new(if recipe == Recipe::DamageCreature {
                "deal damage to a creature"
            } else {
                "deal damage to a player"
            });
            out.cast(def, P0, names::LIGHTNING_BOLT);
            if recipe == Recipe::DamageCreature {
                out.aim(P0, props::FLIER.card);
            } else {
                out.stimuli.push(Stimulus::Aim(Action::answer(
                    P0,
                    DecisionKind::Target,
                    vellum_scenario::Pick::Player { player: P1 },
                )));
            }
            out
        }
        Recipe::Destroy(player) | Recipe::CreateTokens(player) => {
            let creates = matches!(recipe, Recipe::CreateTokens(_));
            let caster = if creates {
                if player == P0 { P1 } else { P0 }
            } else {
                player
            };
            let mut out = new(if creates {
                "create tokens"
            } else {
                "destroy a creature"
            });
            let mut target = props::FLIER.card;
            if caster == P1 {
                out.permanent(P1, names::PLAINS);
                if !def.front().types.contains(Types::CREATURE) || creates {
                    out.permanent(P0, props::VANILLA.card);
                    target = props::VANILLA.card;
                } else {
                    target = source;
                }
            }
            out.own_turn(caster);
            out.cast(def, caster, names::GET_LOST);
            out.aim(caster, target);
            out
        }
        Recipe::BoltSource => {
            let mut out = new("deal damage to the source");
            if place == Place::Hand {
                out.cast(def, P0, def.name);
            }
            out.permanent(P1, names::MOUNTAIN);
            out.own_turn(P1);
            out.cast(def, P1, names::LIGHTNING_BOLT);
            out.aim(P1, source);
            out
        }
        Recipe::RemoveSource => super::spells::target_source(def, place, source, P1),
        Recipe::RemoveSourceCastFor(i) => super::spells::paid_removal(def, place, source, i),
        Recipe::TargetSource(player) => super::spells::target_source(def, place, source, player),
        Recipe::ReturnCreature => {
            let mut out = new("return a creature from exile");
            out.cast(def, P0, names::FLICKERWISP);
            out.aim(P0, props::FLIER.card);
            out.stimuli.push(Stimulus::PassUntil(TURN, TurnStep::End));
            out
        }
        Recipe::Crimes(player) => super::spells::crimes(def, place, player),
        Recipe::RingTempts(player) => super::spells::ring_tempts(def, place, player),
        Recipe::RollDie(player) => super::acts::roll_die(def, place, player),
        Recipe::FlipCoins(player) => super::acts::flip_coins(def, place, player),
        Recipe::CopySpell(player) => super::spells::copy_spell(def, place, player),
        Recipe::Act(player, act) => super::spells::act(def, place, player, act)
            .or_else(|| super::acts::act(def, place, player, act))?,
        Recipe::Expend(player, n) => super::spells::expend(def, place, player, n),
        Recipe::ActivateFor(player, n) => super::acts::activate_for(def, place, player, n)?,
        Recipe::PayFrom(player, from) => super::spells::pay_from(def, place, player, from)?,
        Recipe::Mutate => {
            let mut out = new("mutate a creature");
            out.permanent(P0, props::VANILLA.card);
            let (index, _) = def
                .front()
                .casting
                .iter()
                .enumerate()
                .find(|(_, option)| matches!(option, CastingOption::Mutate { .. }))?;
            out.stimuli.push(Stimulus::Try(Action::Cast {
                player: P0,
                card: def.name,
                face: FaceIx::FRONT,
                costs: Castings::only(u8::try_from(index).ok()?),
            }));
            out
        }
        Recipe::DefeatBattle => super::battles::defeat(def, place)?,
        Recipe::AttackBattle => super::battles::attack(def, place),
        Recipe::RemoveLastCounter(kind) => {
            let mut out = new("remove the source's last counter");
            let (index, _) = def.front().abilities.iter().enumerate().find(|(_, a)| {
                matches!(a.body(), Behavior::Data(Effect::Counters(CounterEffect::RemoveCounters { kind: Some(removed), .. })) if *removed == kind)
            })?;
            let setup = &mut out.start.setup.players[P0.index()];
            let mut permanents = setup.permanents.to_vec();
            let permanent = permanents.iter_mut().find(|p| p.card == def.name)?;
            *permanent = permanent.counters(kind, 1);
            setup.permanents = Vec::leak(permanents);
            out.stimuli.push(Stimulus::Try(Action::activate(
                P0,
                source,
                u8::try_from(index).ok()?,
            )));
            out
        }
        Recipe::EmptyHand => {
            let mut out = new("observe the source with an empty hand");
            out.start.setup.players[P0.index()].hand = &[];
            out.stimuli
                .push(Stimulus::PassUntil(TURN, TurnStep::PostcombatMain));
            out.stimuli.push(Stimulus::Keep);
            out
        }
        Recipe::ObserveState | Recipe::WithoutPermanent(_) => {
            let mut out = new("wait for the state condition");
            if let Recipe::WithoutPermanent(filter) = recipe {
                for player in [Seat::P0, Seat::P1] {
                    let setup = &mut out.start.setup.players[player.index()];
                    setup.permanents = Vec::leak(
                        setup
                            .permanents
                            .iter()
                            .copied()
                            .filter(|p| {
                                p.card == def.name
                                    || CARDS.get(p.card).is_none_or(|def| {
                                        !matches(filter, def, player, Zone::Battlefield)
                                    })
                            })
                            .collect(),
                    );
                }
            }
            out.stimuli
                .push(Stimulus::PassUntil(TURN, TurnStep::PostcombatMain));
            out
        }
    };
    Some(out)
}

/// Whether `def` is a land that `filter` accepts under the control of player 0.
pub(in crate::derive) fn matches_land(def: &CardDef, filter: Filter) -> bool {
    def.front().types.contains(vellum_card::Types::LAND)
        && matches(filter, def, P0, Zone::Battlefield)
}
