// Generated from the card store by `just card header`: notes go below the end marker.
//! Shifting Sliver {3}{U}
//! Creature — Sliver, 2/2
//!
//! Slivers can't be blocked except by Slivers.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShiftingSliver
    .abilities(&[Ability::rule_change(&blocked_by(
        permanents(Filter::Subtype(Subtype::Sliver)),
        BlockedBy::OnlyMatching(&Filter::Subtype(Subtype::Sliver)),
    ))])
    .card();
