// Generated from the card store by `just card header`: notes go below the end marker.
//! Hive Mind {5}{U}
//! Enchantment
//!
//! Whenever a player casts an instant or sorcery spell, each other player copies that spell. Each
//! of those players may choose new targets for their copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiveMind
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, instant_or_sorcery())).effect(
            &Effect::ForEachPlayer {
                players: Players::EachOther(&Players::ControllerOf(Objects::TriggeredOn)),
                starting_with_you: false,
                effect: &copy_spell_for(Players::ThatPlayer, Objects::TriggeredOn),
            },
        ),
    ])
    .card();
