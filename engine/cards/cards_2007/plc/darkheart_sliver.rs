// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkheart Sliver {B}{G}
//! Creature — Sliver, 2/2
//!
//! All Slivers have "Sacrifice this permanent: You gain 3 life."
// End of the generated card header.
// Provisional (unread cbd67720ea85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkheartSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&gain_life(you(), 3))
    ])
    .card();
