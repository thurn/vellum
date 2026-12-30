// Generated from the card store by `just card header`: notes go below the end marker.
//! Bane's Contingency {1}{U}{U}
//! Instant
//!
//! Counter target spell. If that spell targets a commander you control, instead counter that spell,
//! scry 2, then draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BanesContingency
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_else(
            Condition::TargetsControlledCommander(target()),
            &sequence(&[counter(target()), scry(you(), 2), draw(you(), 1)]),
            &counter(target()),
        ))])
    .card();
