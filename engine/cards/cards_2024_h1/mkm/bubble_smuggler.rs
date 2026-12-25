// Generated from the card store by `just card header`: notes go below the end marker.
//! Bubble Smuggler {1}{U}
//! Creature — Octopus Fish, 2/1
//!
//! Disguise {5}{U} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
//! As this creature is turned face up, put four +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BubbleSmuggler
    .abilities(&[Ability::replacing(
        &Replacement::turned_face_up_with_counters(CounterKind::PlusOne, &Amount::Fixed(4)),
    )])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{5}{U}")))])
    .card();
