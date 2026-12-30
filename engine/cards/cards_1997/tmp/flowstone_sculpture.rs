// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Sculpture {6}
//! Artifact Creature — Shapeshifter, 4/4
//!
//! {2}, Discard a card: Put a +1/+1 counter on this creature or this creature gains flying, first
//! strike, or trample. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneSculpture
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::discard(Filter::Any)])).effect(
            &one_of(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                modify_by_choice(
                    this(),
                    &[
                        Modification::AddKeywords(Keywords::FLYING),
                        Modification::AddKeywords(Keywords::FIRST_STRIKE),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::Indefinite,
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
