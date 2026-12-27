// Generated from the card store by `just card header`: notes go below the end marker.
//! Predator's Gambit {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+1.
//! Enchanted creature has intimidate as long as its controller controls no other creatures. (It
//! can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The enchanted creature is one of them, so one creature means no other.
const ITS_CONTROLLERS_CREATURES: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::ControllerOf(Objects::AttachedTo),
    filter: creature(),
});

pub static CARD: CardDef = Printed::PredatorsGambit
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Compare(
                ITS_CONTROLLERS_CREATURES,
                Comparison::AtMost,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::INTIMIDATE)],
        }),
    ])
    .card();
