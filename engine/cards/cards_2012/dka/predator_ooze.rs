// Generated from the card store by `just card header`: notes go below the end marker.
//! Predator Ooze {G}{G}{G}
//! Creature — Ooze, 1/1
//!
//! Indestructible (Damage and effects that say "destroy" don't destroy this creature.)
//! Whenever this creature attacks, put a +1/+1 counter on it.
//! Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredatorOoze
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::A(Filter::All(&[
                creature(),
                Filter::DealtDamageByThisThisTurn,
            ])),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
