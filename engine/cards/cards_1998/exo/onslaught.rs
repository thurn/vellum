// Generated from the card store by `just card header`: notes go below the end marker.
//! Onslaught {R}
//! Enchantment
//!
//! Whenever you cast a creature spell, tap target creature.
// End of the generated card header.
// Phase draft 195d3ebf327a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Onslaught
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .target(&TargetSpec::creature())
    .effect(&Effect::Tap(target()))])
    .card();
