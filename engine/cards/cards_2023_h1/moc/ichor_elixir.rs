// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichor Elixir {4}
//! Artifact
//!
//! If you would roll one or more planar dice, instead roll that many planar dice plus one and
//! ignore one.
//! {T}: Add {C}{C}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IchorElixir
    .abilities(&[
        Ability::replacing(&Replacement::extra_planar_die(Players::You)),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
