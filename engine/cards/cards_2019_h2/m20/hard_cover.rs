// Generated from the card store by `just card header`: notes go below the end marker.
//! Hard Cover {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +0/+2 and has "{T}: Draw a card, then discard a card."
// End of the generated card header.
// Provisional (unread b51f2b023fdf, rulings, ui): `just set debt` says what is left to settle.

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
