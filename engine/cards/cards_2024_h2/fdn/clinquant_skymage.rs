// Generated from the card store by `just card header`: notes go below the end marker.
//! Clinquant Skymage {3}{U}
//! Creature — Bird Wizard, 1/1
//!
//! Flying
//! Whenever you draw a card, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread c37eff9032e4, rulings, ui): `just set debt` says what is left to settle.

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
