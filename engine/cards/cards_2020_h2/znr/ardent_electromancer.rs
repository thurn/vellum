// Generated from the card store by `just card header`: notes go below the end marker.
//! Ardent Electromancer {2}{R}
//! Creature — Human Wizard, 3/2
//!
//! When this creature enters, add {R} for each creature in your party. (Your party consists of up
//! to one each of Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (unread 41d1b5f090d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArdentElectromancer
    .abilities(&[when_enters(&add_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Party(Players::You),
    ))])
    .card();
