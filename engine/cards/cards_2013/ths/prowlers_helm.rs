// Generated from the card store by `just card header`: notes go below the end marker.
//! Prowler's Helm {2}
//! Artifact — Equipment
//!
//! Equipped creature can't be blocked except by Walls.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProwlersHelm
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::OnlyMatching(&Filter::Subtype(Subtype::Wall)),
        )),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
