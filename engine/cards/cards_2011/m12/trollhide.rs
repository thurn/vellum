// Generated from the card store by `just card header`: notes go below the end marker.
//! Trollhide {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has "{1}{G}: Regenerate this creature." (The next time the
//! creature would be destroyed this turn, instead tap it, remove it from combat, and heal all
//! damage on it.)
// End of the generated card header.
// Provisional (unread ed6d2aa9b4a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Trollhide
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
