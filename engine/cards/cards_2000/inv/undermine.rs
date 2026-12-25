// Generated from the card store by `just card header`: notes go below the end marker.
//! Undermine {U}{U}{B}
//! Instant
//!
//! Counter target spell. Its controller loses 3 life.
// End of the generated card header.
// Provisional (unread 234c7c87808d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Undermine
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            lose_life(controller_of(target()), 3),
        ]))])
    .card();
