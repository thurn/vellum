// Generated from the card store by `just card header`: notes go below the end marker.
//! Fend Off {1}{W}
//! Instant
//!
//! Prevent all combat damage that would be dealt by target creature this turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FendOff
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::By,
                true,
            )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
