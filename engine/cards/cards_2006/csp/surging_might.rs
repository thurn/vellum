// Generated from the card store by `just card header`: notes go below the end marker.
//! Surging Might {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2.
//! Ripple 4 (When you cast this spell, you may reveal the top four cards of your library. You may
//! cast spells with the same name as this spell from among those cards without paying their mana
//! costs. Put the rest on the bottom of your library.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurgingMight
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::ripple(4),
    ])
    .card();
