// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloomlance {3}{B}{B}
//! Sorcery
//!
//! Destroy target creature. If that creature was green or white, its controller discards a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gloomlance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(target(), Filter::Colors(Colors::GREEN.union(Colors::WHITE))),
            &sequence(&[destroy(target()), discard(controller_of(target()), 1)]),
            &destroy(target()),
        ))])
    .card();
