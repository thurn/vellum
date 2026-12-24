// Generated from the card store by `just card header`: notes go below the end marker.
//! Renewed Faith {2}{W}
//! Instant
//!
//! You gain 6 life.
//! Cycling {1}{W} ({1}{W}, Discard this card: Draw a card.)
//! When you cycle this card, you may gain 2 life.
// End of the generated card header.
// Provisional (unread de72bc8b3231, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenewedFaith
    .abilities(&[
        Ability::spell().effect(&gain_life(you(), 6)),
        Ability::cycling(mana("{1}{W}")),
        Ability::when_cycled(&may(you(), &gain_life(you(), 2))),
    ])
    .card();
