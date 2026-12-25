// Generated from the card store by `just card header`: notes go below the end marker.
//! Screeching Sliver {U}
//! Creature — Sliver, 1/1
//!
//! All Slivers have "{T}: Target player mills a card."
// End of the generated card header.
// Provisional (unread 4315da59e193, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreechingSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 1))])
    .card();
