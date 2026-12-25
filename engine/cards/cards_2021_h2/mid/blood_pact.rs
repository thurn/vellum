// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Pact {2}{B}
//! Instant
//!
//! Target player draws two cards and loses 2 life.
// End of the generated card header.
// Provisional (unread 3677be5d6dbf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodPact
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(target_player(), 2),
            lose_life(target_player(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
