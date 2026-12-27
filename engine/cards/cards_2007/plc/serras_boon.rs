// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra's Boon {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+2 as long as it's white. Otherwise, it gets -2/-1.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static IS_WHITE: Condition = Condition::Is(Objects::AttachedTo, Filter::Colors(Colors::WHITE));

pub static CARD: CardDef = Printed::SerrasBoon
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(IS_WHITE),
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Not(&IS_WHITE)),
            modifications: &[Modification::ModifyPt(-2, -1)],
        }),
    ])
    .card();
