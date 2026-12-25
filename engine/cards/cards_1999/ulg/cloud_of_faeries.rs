// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloud of Faeries {1}{U}
//! Creature — Faerie, 1/1
//!
//! Flying
//! When this creature enters, untap up to two lands.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread d836128184ee, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudOfFaeries
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&untap_up_to(
            you(),
            2,
            permanents(Filter::Types(Types::LAND)),
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
