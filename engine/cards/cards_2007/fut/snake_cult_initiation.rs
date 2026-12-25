// Generated from the card store by `just card header`: notes go below the end marker.
//! Snake Cult Initiation {3}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has poisonous 3. (Whenever it deals combat damage to a player, that player
//! gets three poison counters. A player with ten or more poison counters loses the game.)
// End of the generated card header.
// Provisional (unread f64ce17a5eab, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnakeCultInitiation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::poisonous(3)])
    .card();
