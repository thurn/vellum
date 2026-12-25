// Generated from the card store by `just card header`: notes go below the end marker.
//! Clot Sliver {1}{B}
//! Creature — Sliver, 1/1
//!
//! All Slivers have "{2}: Regenerate this permanent."
// End of the generated card header.
// Provisional (unread 28961849b5d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClotSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::activated(Cost::mana(mana("{2}"))).effect(&regenerate(this()))])
    .card();
