// Generated from the card store by `just card header`: notes go below the end marker.
//! Sapphire Drake {5}{U}
//! Creature — Drake, 4/4
//!
//! Flying
//! Each creature you control with a +1/+1 counter on it has flying.
// End of the generated card header.
// Phase draft 38de781ff7b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SapphireDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_counter(CounterKind::PlusOne),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
