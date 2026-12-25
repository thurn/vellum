// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostflame Sliver {B}{R}
//! Creature — Sliver, 2/2
//!
//! All Slivers are colorless.
// End of the generated card header.
// Provisional (unread a23a7ff07798, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostflameSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::SetColors(Colors::NONE)],
    })])
    .card();
