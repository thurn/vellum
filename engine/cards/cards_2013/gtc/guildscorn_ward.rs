// Generated from the card store by `just card header`: notes go below the end marker.
//! Guildscorn Ward {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has protection from multicolored.
// End of the generated card header.
// Provisional (unread dc653a67555e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuildscornWard
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::MULTICOLORED)],
        }),
    ])
    .card();
