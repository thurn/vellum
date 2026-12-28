// Generated from the card store by `just card header`: notes go below the end marker.
//! Leave No Trace {1}{W}
//! Instant
//!
//! Radiance — Destroy target enchantment and each other enchantment that shares a color with it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RADIANCE: Objects = Objects::And(
    &target(),
    &permanents(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::SharesColorWithObjects(&target()),
    ])),
);

pub static CARD: CardDef = Printed::LeaveNoTrace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT)))
        .effect(&destroy(RADIANCE))])
    .flavor_words(&[FlavorWord::new(0, "Radiance")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
