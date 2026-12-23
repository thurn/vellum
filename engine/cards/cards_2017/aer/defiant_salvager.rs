// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiant Salvager {2}{B}
//! Creature — Aetherborn Artificer, 2/2
//!
//! Sacrifice an artifact or creature: Put a +1/+1 counter on this creature. Activate only as a
//! sorcery.
// End of the generated card header.
// Phase draft 72a2aaa347e0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefiantSalvager
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))]))
        .as_a_sorcery()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
