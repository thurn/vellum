// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadmobile {2}{B}
//! Artifact — Vehicle, 3/3
//!
//! Menace
//! {1}, Sacrifice another artifact or creature: Put a +1/+1 counter on this Vehicle.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread dc1c8280472c, rulings, ui): `just set debt` says what is left to settle.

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
