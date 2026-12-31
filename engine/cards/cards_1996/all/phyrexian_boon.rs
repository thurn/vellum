// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Boon {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+1 as long as it's black. Otherwise, it gets -1/-2.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLACK: Condition = Condition::Is(Objects::AttachedTo, Filter::Colors(Colors::BLACK));

pub static CARD: CardDef = Printed::PhyrexianBoon
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(BLACK),
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Not(&BLACK)),
            modifications: &[Modification::ModifyPt(-1, -2)],
        }),
    ])
    .card();
