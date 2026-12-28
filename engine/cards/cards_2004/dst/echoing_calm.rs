// Generated from the card store by `just card header`: notes go below the end marker.
//! Echoing Calm {1}{W}
//! Instant
//!
//! Destroy target enchantment and all other enchantments with the same name as that enchantment.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoingCalm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(Objects::And(
            &target(),
            &Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::SameNameAs(&target()),
            ]))),
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
