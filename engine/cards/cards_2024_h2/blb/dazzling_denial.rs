// Generated from the card store by `just card header`: notes go below the end marker.
//! Dazzling Denial {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2}. If you control a Bird, counter that spell
//! unless its controller pays {4} instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DazzlingDenial
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_else(
            exists(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Bird),
                yours(),
            ]))),
            &unless_its_controller_pays(&counter(target()), mana("{4}")),
            &unless_its_controller_pays(&counter(target()), mana("{2}")),
        ))])
    .card();
