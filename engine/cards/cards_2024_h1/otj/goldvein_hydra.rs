// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldvein Hydra {X}{G}
//! Creature — Hydra, 0/0
//!
//! Vigilance, trample, haste
//! This creature enters with X +1/+1 counters on it.
//! When this creature dies, create a number of tapped Treasure tokens equal to its power.
// End of the generated card header.
// Provisional (unread fc263d099083, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::GoldveinHydra
    .keywords(
        Keywords::HASTE
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_arriving(
            you(),
            &TREASURE,
            Amount::Power(Objects::This),
            Arrival::TAPPED,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
