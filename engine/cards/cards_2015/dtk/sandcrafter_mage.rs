// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandcrafter Mage {2}{W}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, bolster 1. (Choose a creature with the least toughness among
//! creatures you control and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 33037a51f77e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandcrafterMage
    .abilities(&[when_enters(&bolster(1))])
    .card();
