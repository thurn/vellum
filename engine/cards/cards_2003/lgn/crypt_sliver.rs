// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt Sliver {1}{B}
//! Creature — Sliver, 1/1
//!
//! All Slivers have "{T}: Regenerate target Sliver."
// End of the generated card header.
// Provisional (unread bbe85eb4888a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryptSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Sliver),
        ))
        .effect(&regenerate(target()))])
    .card();
