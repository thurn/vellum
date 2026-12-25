// Generated from the card store by `just card header`: notes go below the end marker.
//! Telekinetic Sliver {2}{U}{U}
//! Creature — Sliver, 2/2
//!
//! All Slivers have "{T}: Tap target permanent."
// End of the generated card header.
// Provisional (unread 2afc5c16a006, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelekineticSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&Effect::Tap(target()))])
    .card();
