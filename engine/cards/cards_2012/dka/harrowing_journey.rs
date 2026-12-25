// Generated from the card store by `just card header`: notes go below the end marker.
//! Harrowing Journey {4}{B}
//! Sorcery
//!
//! Target player draws three cards and loses 3 life.
// End of the generated card header.
// Provisional (unread dcc410150d13, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarrowingJourney
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(target_player(), 3),
            lose_life(target_player(), 3),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
