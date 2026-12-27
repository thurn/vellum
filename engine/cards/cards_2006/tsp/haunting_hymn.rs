// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunting Hymn {4}{B}{B}
//! Instant
//!
//! Target player discards two cards. If you cast this spell during your main phase, that player
//! discards four cards instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MAIN_PHASE: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

pub static CARD: CardDef = Printed::HauntingHymn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_else(
            MAIN_PHASE,
            &discard(target_player(), 4),
            &discard(target_player(), 2),
        ))])
    .card();
