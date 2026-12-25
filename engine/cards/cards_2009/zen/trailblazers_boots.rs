// Generated from the card store by `just card header`: notes go below the end marker.
//! Trailblazer's Boots {2}
//! Artifact — Equipment
//!
//! Equipped creature has nonbasic landwalk. (It can't be blocked as long as defending player
//! controls a nonbasic land.)
//! Equip {2}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONBASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
]);

pub static CARD: CardDef = Printed::TrailblazersBoots
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::DefendingPlayerControls(&NONBASIC_LAND),
        )),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
