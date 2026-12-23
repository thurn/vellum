// Generated from the card store by `just card header`: notes go below the end marker.
//! Valley Mightcaller {G}
//! Creature — Frog Warrior, 1/1
//!
//! Trample
//! Whenever another Frog, Rabbit, Raccoon, or Squirrel you control enters, put a +1/+1 counter on
//! this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// Frogs, Rabbits, Raccoons and Squirrels you control.
const KIN: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Frog),
        Filter::Subtype(Subtype::Rabbit),
        Filter::Subtype(Subtype::Raccoon),
        Filter::Subtype(Subtype::Squirrel),
    ]),
    yours(),
]);

pub static CARD: CardDef = Printed::ValleyMightcaller
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::of(TriggerEvent::Enters, Subject::Another(KIN)))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
