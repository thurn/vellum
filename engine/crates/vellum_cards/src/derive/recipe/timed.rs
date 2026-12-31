//! Casts that wait for the time a card's casting restriction names, for a card that no other
//! opening could cast.

use vellum_card::{
    Ability, CardDef, Condition, PlayerDamage, Players, TargetKind, TurnPhase, TurnPoint, TurnStep,
};
use vellum_scenario::{P0, P1};
use vellum_scenario_types::{ME, THEM};

use super::{CombatAction, Opening, Recipe, open_recipe};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN};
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
    openings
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
