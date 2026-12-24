// Generated from the card store by `just card header`: notes go below the end marker.
//! Sapphire Drake {5}{U}
//! Creature — Drake, 4/4
//!
//! Flying
//! Each creature you control with a +1/+1 counter on it has flying.
// End of the generated card header.
// Provisional (unread 38de781ff7b4, rulings, ui): `just set debt` says what is left to settle.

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
