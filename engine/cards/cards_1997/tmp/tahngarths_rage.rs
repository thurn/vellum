// Generated from the card store by `just card header`: notes go below the end marker.
//! Tahngarth's Rage {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+0 as long as it's attacking. Otherwise, it gets -2/-1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static IS_ATTACKING: Condition = Condition::Is(Objects::AttachedTo, Filter::Attacking);
static NOT_ATTACKING: Condition = Condition::Not(&IS_ATTACKING);

pub static CARD: CardDef = Printed::TahngarthsRage
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(IS_ATTACKING),
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(NOT_ATTACKING),
            modifications: &[Modification::ModifyPt(-2, -1)],
        }),
    ])
    .card();
