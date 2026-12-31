// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Armor {4}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Put X +0/+1 counters on target creature, where X is that
//! creature's mana value.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingArmor
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&Effect::AddCounters {
            objects: target(),
            kind: CounterKind::PlusZeroPlusOne,
            count: Amount::ManaValue(target()),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
