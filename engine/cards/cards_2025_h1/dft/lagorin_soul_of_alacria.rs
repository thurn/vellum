// Generated from the card store by `just card header`: notes go below the end marker.
//! Lagorin, Soul of Alacria {G}{W}
//! Legendary Creature — Beast Mount, 1/1
//!
//! Flying
//! Whenever Lagorin attacks while saddled, put a +1/+1 counter on each of up to two target Mounts
//! and/or Vehicles.
//! Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LagorinSoulOfAlacria
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Mount),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::saddle(1),
    ])
    .card();
