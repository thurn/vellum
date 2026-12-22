// Generated from the card store by `just card header`: notes go below the end marker.
//! Krakilin {X}{G}{G}
//! Creature — Beast, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Phase draft e4cbe6c77d35: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Krakilin
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this())),
    ])
    .card();
