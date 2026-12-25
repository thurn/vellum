// Generated from the card store by `just card header`: notes go below the end marker.
//! Edge of the Divinity {W/B}
//! Enchantment — Aura
//!
//! Enchant creature
//! As long as enchanted creature is white, it gets +1/+2.
//! As long as enchanted creature is black, it gets +2/+1.
// End of the generated card header.
// Provisional (unread 1d5f08eab6fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EdgeOfTheDivinity
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::WHITE),
            )),
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::BLACK),
            )),
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
    ])
    .card();
