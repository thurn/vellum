// Generated from the card store by `just card header`: notes go below the end marker.
//! Fall of the Gavel {3}{W}{U}
//! Instant
//!
//! Counter target spell. You gain 5 life.
// End of the generated card header.
// Provisional (unread c8f8f356b383, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallOfTheGavel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[counter(target()), gain_life(you(), 5)]))])
    .card();
