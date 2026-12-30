// Generated from the card store by `just card header`: notes go below the end marker.
//! Don't Blink {1}{U}
//! Instant
//!
//! Until end of turn, if one or more creatures would enter from exile or after being cast from
//! exile, their owners shuffle them into their libraries instead.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DontBlink
    .abilities(&[
        Ability::spell().effect(&replace_until(
            &Replacement::shuffled_entering_from_exile(&creature()),
            Duration::EndOfTurn,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
