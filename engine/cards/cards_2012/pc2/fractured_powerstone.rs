// Generated from the card store by `just card header`: notes go below the end marker.
//! Fractured Powerstone {2}
//! Artifact
//!
//! {T}: Add {C}.
//! {T}: Roll the planar die. Activate only as a sorcery.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FracturedPowerstone
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .effect(&Effect::Keyword(&KeywordEffect::RollPlanarDie))
            .as_a_sorcery(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
