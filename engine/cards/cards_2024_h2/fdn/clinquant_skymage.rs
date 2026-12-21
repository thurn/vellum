// Generated from the card store by `just card header`: notes go below the end marker.
//! Clinquant Skymage {3}{U}
//! Creature — Bird Wizard, 1/1
//!
//! Flying
//! Whenever you draw a card, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft c37eff9032e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClinquantSkymage
    .keywords(Keywords::FLYING)
    .abilities(
        &[
            Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
                this(),
                CounterKind::PlusOne,
                1,
            )),
        ],
    )
    .card();
