// Generated from the card store by `just card header`: notes go below the end marker.
//! Endrider Catalyzer {1}{R}
//! Creature — Human Warrior, 3/1
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Max speed — {T}: Add {R}{R}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndriderCatalyzer
    .abilities(&[
        Ability::start_your_engines(),
        Ability::max_speed(Ability::tap_for_mana(ManaSet::of(ManaColor::Red, 2))),
    ])
    .card();
