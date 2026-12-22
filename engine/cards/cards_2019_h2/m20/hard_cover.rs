// Generated from the card store by `just card header`: notes go below the end marker.
//! Hard Cover {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +0/+2 and has "{T}: Draw a card, then discard a card."
// End of the generated card header.
// Phase draft b51f2b023fdf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HardCover
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 2), Modification::grant(0)],
        }),
    ])
    .grants(
        &[Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))],
    )
    .card();
