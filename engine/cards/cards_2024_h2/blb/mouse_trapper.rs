// Generated from the card store by `just card header`: notes go below the end marker.
//! Mouse Trapper {2}{W}
//! Creature — Mouse Soldier, 3/2
//!
//! Flash
//! Valiant — Whenever this creature becomes the target of a spell or ability you control for the
//! first time each turn, tap target creature an opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MouseTrapper
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(
        &Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::You),
    )
    .first_time_each_turn()
    .valiant()
    .target(&TargetSpec::permanent(Filter::All(&[
        creature(),
        Filter::Whose(&Players::EachOpponent),
    ])))
    .effect(&Effect::Tap(target()))])
    .card();
