// Generated from the card store by `just card header`: notes go below the end marker.
//! Big Bertha {X}{G}
//! Legendary Creature — Mutant Hero, 1/1
//!
//! Vigilance
//! Big Bertha enters with X +1/+1 counters on her.
//! {1}{G}, {T}: Put a +1/+1 counter on Big Bertha.
// End of the generated card header.
// Phase draft f2fc043f8272: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BigBertha
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
