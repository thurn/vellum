// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning-Tree Emissary {R/G}{R/G}
//! Creature — Human Shaman, 2/2
//!
//! When this creature enters, add {R}{G}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningTreeEmissary
    .abilities(&[when_enters(&sequence(&[
        add_mana_of_kind(Players::You, ManaColor::Red, Amount::Fixed(1)),
        add_mana_of_kind(Players::You, ManaColor::Green, Amount::Fixed(1)),
    ]))])
    .card();
