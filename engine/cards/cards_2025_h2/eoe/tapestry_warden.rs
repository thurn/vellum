// Generated from the card store by `just card header`: notes go below the end marker.
//! Tapestry Warden {3}{G}
//! Artifact Creature — Robot Soldier, 3/4
//!
//! Vigilance
//! Each creature you control with toughness greater than its power assigns combat damage equal to
//! its toughness rather than its power.
//! Each creature you control with toughness greater than its power stations permanents using its
//! toughness rather than its power.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOUGH_CREATURES: Objects = permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::stat(Stat::Toughness, Comparison::MoreThan, StatValue::OwnPower),
]));

pub static CARD: CardDef = Printed::TapestryWarden
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::rule_change(&assigns_combat_damage(TOUGH_CREATURES, Assigns::Toughness)),
        Ability::rule_change(&stations_with_toughness(TOUGH_CREATURES)),
    ])
    .card();
