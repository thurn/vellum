// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Tactician {4}{W}
//! Creature — Bird Soldier, 2/3
//!
//! Flying
//! When this creature enters, bolster 1. (Choose a creature with the least toughness among
//! creatures you control and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 8622ec05b3ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenTactician
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&bolster(1))])
    .card();
