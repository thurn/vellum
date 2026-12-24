// Generated from the card store by `just card header`: notes go below the end marker.
//! Krakilin {X}{G}{G}
//! Creature — Beast, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread e4cbe6c77d35, rulings, ui): `just set debt` says what is left to settle.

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
