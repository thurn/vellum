// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadmobile {2}{B}
//! Artifact — Vehicle, 3/3
//!
//! Menace
//! {1}, Sacrifice another artifact or creature: Put a +1/+1 counter on this Vehicle.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft dc1c8280472c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dreadmobile
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice_another(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]))],
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::crew(1),
    ])
    .card();
