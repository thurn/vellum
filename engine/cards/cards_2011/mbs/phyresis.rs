// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyresis {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has infect. (It deals damage to creatures in the form of -1/-1 counters and
//! to players in the form of poison counters.)
// End of the generated card header.
// Provisional (unread acc048d7d25d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Phyresis
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INFECT)],
        }),
    ])
    .card();
