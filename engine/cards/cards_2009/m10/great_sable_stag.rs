// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Sable Stag {1}{G}{G}
//! Creature — Elk, 3/3
//!
//! This spell can't be countered.
//! Protection from blue and from black (This creature can't be blocked, targeted, dealt damage, or
//! enchanted by anything blue or black.)
// End of the generated card header.
// Phase draft a8b89e88d4ce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreatSableStag
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLUE.union(Colors::BLACK),
            ))],
        }),
    ])
    .card();
