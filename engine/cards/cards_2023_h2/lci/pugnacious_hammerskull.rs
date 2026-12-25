// Generated from the card store by `just card header`: notes go below the end marker.
//! Pugnacious Hammerskull {2}{G}
//! Creature — Dinosaur, 6/6
//!
//! Whenever this creature attacks while you don't control another Dinosaur, put a stun counter on
//! it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PugnaciousHammerskull
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .triggers_while(&Condition::Compare(
            Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dinosaur),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ])))),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&add_counters(this(), CounterKind::Stun, 1))])
    .card();
