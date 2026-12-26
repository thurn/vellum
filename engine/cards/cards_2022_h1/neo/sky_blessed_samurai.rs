// Generated from the card store by `just card header`: notes go below the end marker.
//! Sky-Blessed Samurai {6}{W}
//! Enchantment Creature — Human Samurai, 4/4
//!
//! Affinity for enchantments (This spell costs {1} less to cast for each enchantment you control.)
//! Flying
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This spell costs {1} less to cast for each enchantment you control."
static AFFINITY_FOR_ENCHANTMENTS: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Types(Types::ENCHANTMENT),
            Filter::Whose(&Players::You),
        ]),
    }));

pub static CARD: CardDef = Printed::SkyBlessedSamurai
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::affinity(&AFFINITY_FOR_ENCHANTMENTS)])
    .card();
