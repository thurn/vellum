// Generated from the card store by `just card header`: notes go below the end marker.
//! Nesting Grounds
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Move a counter from target permanent you control onto a second target permanent.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NestingGrounds
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .targeting(&[
                TargetSpec::permanent(yours()),
                TargetSpec::permanent(Filter::Any).distinct(),
            ])
            .effect(&move_any_counter(target(), nth_target(1)))
            .as_a_sorcery(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
