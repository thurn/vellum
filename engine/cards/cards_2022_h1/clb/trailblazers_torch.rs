// Generated from the card store by `just card header`: notes go below the end marker.
//! Trailblazer's Torch {4}
//! Artifact — Equipment
//!
//! When this Equipment enters, you take the initiative.
//! Whenever equipped creature becomes blocked, it deals 2 damage to each creature blocking it.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrailblazersTorch
    .abilities(&[Ability::equip(mana("{1}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
