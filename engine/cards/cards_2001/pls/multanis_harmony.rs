// Generated from the card store by `just card header`: notes go below the end marker.
//! Multani's Harmony {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (unread d111a8ddc28b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MultanisHarmony
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
