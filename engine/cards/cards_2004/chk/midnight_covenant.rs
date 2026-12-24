// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Covenant {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{B}: This creature gets +1/+1 until end of turn."
// End of the generated card header.
// Provisional (unread 6db3581dd7e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MidnightCovenant
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
