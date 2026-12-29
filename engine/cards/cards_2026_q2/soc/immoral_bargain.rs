// Generated from the card store by `just card header`: notes go below the end marker.
//! Immoral Bargain {1}{B}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice X creatures.
//! Destroy X target nonland permanents.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImmoralBargain
    .additional_cost(&[CostPart::sacrifice_x(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(TargetKind::Permanent, nonland()))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
