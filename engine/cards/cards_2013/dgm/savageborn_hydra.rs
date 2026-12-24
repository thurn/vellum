// Generated from the card store by `just card header`: notes go below the end marker.
//! Savageborn Hydra {X}{R}{G}
//! Creature — Hydra, 0/0
//!
//! Double strike
//! This creature enters with X +1/+1 counters on it.
//! {1}{R/G}: Put a +1/+1 counter on this creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 342b4d1c65d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavagebornHydra
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::activated(Cost::mana(mana("{R/G}{1}")))
            .as_a_sorcery()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
