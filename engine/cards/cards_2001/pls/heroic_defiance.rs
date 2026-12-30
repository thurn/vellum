// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroic Defiance {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3 unless it shares a color with the most common color among all
//! permanents or a color tied for most common.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeroicDefiance
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Not(&Condition::Is(
                Objects::AttachedTo,
                Filter::SharesMostCommonColor,
            ))),
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
    ])
    .card();
