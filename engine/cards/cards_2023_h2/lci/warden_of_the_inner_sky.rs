// Generated from the card store by `just card header`: notes go below the end marker.
//! Warden of the Inner Sky {W}
//! Creature — Human Soldier, 1/2
//!
//! As long as this creature has three or more counters on it, it has flying and vigilance.
//! Tap three untapped artifacts and/or creatures you control: Put a +1/+1 counter on this creature.
//! Scry 1. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WardenOfTheInnerSky
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::AllCounters(&Objects::This),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::VIGILANCE),
            )],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::tap_n(
            Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), creature()]),
            3,
        )]))
        .as_a_sorcery()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            scry(you(), 1),
        ])),
    ])
    .card();
