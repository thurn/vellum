// Generated from the card store by `just card header`: notes go below the end marker.
//! Peregrine Drake {4}{U}
//! Creature — Drake, 2/3
//!
//! Flying
//! When this creature enters, untap up to five lands.
// End of the generated card header.
// Provisional (unread 2aab6938a81d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeregrineDrake
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&untap_up_to(
        you(),
        5,
        permanents(Filter::Types(Types::LAND)),
    ))])
    .card();
