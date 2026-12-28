// Generated from the card store by `just card header`: notes go below the end marker.
//! Clutch of Undeath {3}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3 as long as it's a Zombie. Otherwise, it gets -3/-3.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ZOMBIE: Condition = Condition::Is(Objects::AttachedTo, Filter::Subtype(Subtype::Zombie));

pub static CARD: CardDef = Printed::ClutchOfUndeath
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(ZOMBIE),
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Not(&ZOMBIE)),
            modifications: &[Modification::ModifyPt(-3, -3)],
        }),
    ])
    .card();
