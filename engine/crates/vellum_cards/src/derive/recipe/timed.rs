//! Casts that wait for the time a card's casting restriction names, for a card that no other
//! opening could cast.

use vellum_card::{
    Ability, CardDef, Condition, CostAction, CostPart, Filter, PlayerDamage, Players, TargetKind,
    TurnPhase, TurnPoint, TurnStep, Types,
};
use vellum_scenario::{P0, P1};
use vellum_scenario_types::{ME, THEM};

use super::{CombatAction, Opening, Recipe, open_recipe};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN, partners};
use crate::names;

/// The openings that wait for the casting restriction of `def`'s front face.
pub(in crate::derive) fn timed_openings(def: &'static CardDef) -> Vec<Opening> {
    let Some(condition) = def.front().cast_condition else {
        return Vec::new();
    };
    let has = |wanted: fn(&Condition) -> bool| condition.any(&wanted);
    let mut openings = Vec::new();
    // "Only during an opponent's turn", or one before its attackers are declared.
    if has(|c| {
        matches!(
            c,
            Condition::TurnOf(Players::EachOpponent)
                | Condition::During {
                    turn: Some(Players::EachOpponent),
                    point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
                }
        )
    }) {
        let mut out = Opening::new(def, Place::Hand, "cast on the opponent's turn");
        out.own_turn(P1);
        out.stimuli.push(Stimulus::PassPriorityTo(P0));
        out.cast(def, P0, def.name);
        openings.push(out);
    }
    if has(|c| {
        matches!(
            c,
            Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::DeclareAttackers),
            }
        )
    }) {
        openings.extend(open_recipe(
            def,
            Place::Hand,
            Recipe::TargetAttacker {
                attacker: P0,
                action: CombatAction::Cast,
                step: TurnStep::DeclareAttackers,
                through_damage: true,
            },
        ));
    }
    // "Cast this spell only during combat. Return target creature card from your graveyard to the
    // battlefield" (Cauldron Dance): the opening that waits for combat has no such card there.
    if has(|c| {
        matches!(
            c,
            Condition::During {
                turn: None | Some(Players::You),
                point: TurnPoint::Phase(TurnPhase::Combat),
            }
        )
    }) {
        openings.extend(combat_graveyard_target(def));
    }
    // "Only after combat", for which the opponent has attacked by the end step.
    if has(|c| {
        matches!(
            c,
            Condition::During {
                point: TurnPoint::Step(TurnStep::PostcombatMain),
                ..
            }
        )
    }) {
        let mut out = Opening::new(def, Place::Hand, "cast after the opponent's combat");
        out.stimuli.extend([
            Stimulus::PassUntil(LAST_TURN, TurnStep::End),
            Stimulus::PassPriorityTo(P0),
        ]);
        out.cast(def, P0, def.name);
        openings.push(out);
    }
    // "Only if you were dealt damage this turn by a red instant or sorcery spell."
    if has(|c| {
        matches!(
            c,
            Condition::DamageHistory(PlayerDamage::BySpellThisTurn(_))
        )
    }) {
        let mut out = Opening::new(def, Place::Hand, "cast after the opponent's red spell");
        out.permanent(P1, names::MOUNTAIN);
        out.stimuli.push(Stimulus::PassPriorityTo(P1));
        out.cast(def, P1, names::LIGHTNING_BOLT);
        out.stimuli.push(Stimulus::Aim(THEM.targets_player(ME)));
        out.stimuli.push(Stimulus::PassPriorityTo(P0));
        out.cast(def, P0, def.name);
        openings.push(out);
    }
    // "Only during your end step" (Necrologia) and "only during an opponent's upkeep"
    // (Festival).
    for (whose, step, label) in [
        (Players::You, TurnStep::End, "cast in your end step"),
        (
            Players::EachOpponent,
            TurnStep::Upkeep,
            "cast in the opponent's upkeep",
        ),
    ] {
        let waits = condition.any(&|c| {
            matches!(
                c,
                Condition::During {
                    turn: Some(turn),
                    point: TurnPoint::Step(at),
                } if *turn == whose && *at == step
            )
        });
        if waits {
            let mut out = Opening::new(def, Place::Hand, label);
            let turn = if whose == Players::You {
                TURN
            } else {
                LAST_TURN
            };
            out.stimuli.extend([
                Stimulus::PassUntil(turn, step),
                Stimulus::PassPriorityTo(P0),
            ]);
            out.cast(def, P0, def.name);
            openings.push(out);
        }
    }
    // "Cast this spell only if an opponent cast a creature spell this turn", in response to one.
    if has(|c| {
        matches!(
            c,
            Condition::CastSpellThisTurn(Players::EachOpponent, Filter::Types(types))
                if types.contains(Types::CREATURE)
        )
    }) {
        openings.push(after_creature_spell(def));
    }
    openings
}

/// The cast in response to the opponent's creature spell.
fn after_creature_spell(def: &'static CardDef) -> Opening {
    let mut out = Opening::new(def, Place::Hand, "cast after the opponent's creature spell");
    out.own_turn(P1);
    out.permanent(P1, names::FOREST);
    out.permanent(P1, names::FOREST);
    out.cast(def, P1, names::GRIZZLY_BEARS);
    out.stimuli.push(Stimulus::PassPriorityTo(P0));
    out.cast(def, P0, def.name);
    out
}

/// The cast with a card to discard, for a spell whose additional cost discards a card that no
/// card in the usual hand is, as the red or green card of Surge of Strength: the simplest such
/// card joins the hand.
pub(in crate::derive) fn discard_opening(def: &'static CardDef) -> Option<Opening> {
    let filter = def
        .front()
        .additional_cost
        .iter()
        .find_map(|part| match part {
            CostPart::Chosen(CostAction::Discard, chosen) => Some(chosen.filter),
            _ => None,
        })?;
    let mut out = Opening::new(def, Place::Hand, "cast with a card to discard");
    let held = |name: &str| out.start.setup.players[P0.index()].hand.contains(&name);
    let (_, discarded) = partners::candidate(def, filter, &held)?;
    out.hand(P0, discarded.card);
    out.admit(def, discarded.card);
    out.cast(def, P0, def.name);
    Some(out)
}

/// The cast at the beginning of combat with a card in a graveyard for each target that is one, or
/// nothing where the spell has no such target.
fn combat_graveyard_target(def: &'static CardDef) -> Option<Opening> {
    let label = "cast during combat on a card in a graveyard";
    let mut out = Opening::new(def, Place::Hand, label);
    let mut buried = false;
    for target in def.front().abilities.iter().flat_map(Ability::targets) {
        if target.kind == TargetKind::GraveyardCard {
            out.graveyard_target(def, target.filter);
            buried = true;
        }
    }
    out.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::BeginningOfCombat),
        Stimulus::PassPriorityTo(P0),
    ]);
    out.cast(def, P0, def.name);
    buried.then_some(out)
}
