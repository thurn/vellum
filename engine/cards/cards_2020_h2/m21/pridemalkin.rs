// Generated from the card store by `just card header`: notes go below the end marker.
//! Pridemalkin {2}{G}
//! Creature — Cat, 2/1
//!
//! When this creature enters, put a +1/+1 counter on target creature you control.
//! Each creature you control with a +1/+1 counter on it has trample. (It can deal excess combat
//! damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Phase draft 23feabbedf19: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pridemalkin
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
