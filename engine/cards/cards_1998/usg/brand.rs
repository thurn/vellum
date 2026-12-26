// Generated from the card store by `just card header`: notes go below the end marker.
//! Brand {R}
//! Instant
//!
//! Gain control of all permanents you own. (This effect lasts indefinitely.)
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 1f6fcf489116, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Brand
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(Filter::Owned(&Players::You)),
            &[Modification::Control],
            Duration::Indefinite,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
