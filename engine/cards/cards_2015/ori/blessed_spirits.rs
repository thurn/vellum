// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Spirits {2}{W}
//! Creature — Spirit, 2/2
//!
//! Flying
//! Whenever you cast an enchantment spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft adc5d5946df4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessedSpirits
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
