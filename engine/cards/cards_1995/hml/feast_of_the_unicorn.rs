// Generated from the card store by `just card header`: notes go below the end marker.
//! Feast of the Unicorn {3}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +4/+0.
// End of the generated card header.
// Provisional (unread fbf47a2db7db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeastOfTheUnicorn
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 0)],
        }),
    ])
    .card();
