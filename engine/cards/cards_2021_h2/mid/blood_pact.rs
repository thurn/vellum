// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Pact {2}{B}
//! Instant
//!
//! Target player draws two cards and loses 2 life.
// End of the generated card header.
// Provisional (unread ffe64b88f2e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodPact
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And])
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(target_player(), 2),
            lose_life(target_player(), 2),
        ]))])
    .card();
