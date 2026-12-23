// Generated from the card store by `just card header`: notes go below the end marker.
//! Bartolomé del Presidio {W}{B}
//! Legendary Creature — Vampire Knight, 2/1
//!
//! Sacrifice another creature or artifact: Put a +1/+1 counter on Bartolomé del Presidio.
// End of the generated card header.
// Phase draft 257b1c35ed11: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BartolomeDelPresidio
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
            ]),
        )]))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
