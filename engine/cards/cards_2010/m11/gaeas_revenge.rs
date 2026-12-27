// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Revenge {5}{G}{G}
//! Creature — Elemental, 8/5
//!
//! This spell can't be countered.
//! Haste
//! This creature can't be the target of nongreen spells or abilities from nongreen sources.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaeasRevenge
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::TargetedBySource(
                Objects::This,
                Filter::Not(&Filter::Colors(Colors::GREEN)),
            ),
            when: When::Never,
        }),
    ])
    .card();
