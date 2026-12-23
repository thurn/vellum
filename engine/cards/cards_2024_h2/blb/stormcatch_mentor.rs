// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormcatch Mentor {U}{R}
//! Creature — Otter Wizard, 1/1
//!
//! Haste
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Instant and sorcery spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormcatchMentor
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::prowess(),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            instant_or_sorcery(),
            SpellCost::Less(1),
        )),
    ])
    .card();
