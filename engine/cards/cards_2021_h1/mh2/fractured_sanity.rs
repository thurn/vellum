// Generated from the card store by `just card header`: notes go below the end marker.
//! Fractured Sanity {U}{U}{U}
//! Sorcery
//!
//! Each opponent mills fourteen cards.
//! Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
//! When you cycle this card, each opponent mills four cards.
// End of the generated card header.
// Provisional (unread 375a6d371cc3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FracturedSanity
    .abilities(&[
        Ability::spell().effect(&mill(each_opponent(), 14)),
        Ability::cycling(mana("{1}{U}")),
        Ability::when_cycled(&mill(each_opponent(), 4)),
    ])
    .card();
