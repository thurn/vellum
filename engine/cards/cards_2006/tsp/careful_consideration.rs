// Generated from the card store by `just card header`: notes go below the end marker.
//! Careful Consideration {2}{U}{U}
//! Instant
//!
//! Target player draws four cards, then discards three cards. If you cast this spell during your
//! main phase, instead that player draws four cards, then discards two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MAIN_PHASE: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

pub static CARD: CardDef = Printed::CarefulConsideration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_else(
            MAIN_PHASE,
            &sequence(&[draw(target_player(), 4), discard(target_player(), 2)]),
            &sequence(&[draw(target_player(), 4), discard(target_player(), 3)]),
        ))])
    .card();
