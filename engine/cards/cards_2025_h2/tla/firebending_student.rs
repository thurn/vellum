// Generated from the card store by `just card header`: notes go below the end marker.
//! Firebending Student {1}{R}
//! Creature — Human Monk, 1/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Firebending X, where X is this creature's power. (Whenever this creature attacks, add X {R}.
//! This mana lasts until end of combat.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirebendingStudent
    .abilities(&[
        Ability::prowess(),
        Ability::firebending(&firebending_mana(Amount::Power(this()))),
    ])
    .card();
