// Generated from the card store by `just card header`: notes go below the end marker.
//! Bane of Progress {4}{G}{G}
//! Creature — Elemental, 2/2
//!
//! When this creature enters, destroy all artifacts and enchantments. Put a +1/+1 counter on this
//! creature for each permanent destroyed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaneOfProgress
    .abilities(&[when_enters(&sequence(&[
        destroy(permanents(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]))),
        Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::DestroyedThisWay,
        },
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
