// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursed Flesh {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -1/-1 and has fear. (It can't be blocked except by artifact creatures
//! and/or black creatures.)
// End of the generated card header.
// Provisional (unread 275278f75a6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CursedFlesh
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(-1, -1),
                Modification::AddKeywords(Keywords::FEAR),
            ],
        }),
    ])
    .card();
