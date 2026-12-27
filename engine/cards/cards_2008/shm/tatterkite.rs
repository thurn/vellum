// Generated from the card store by `just card header`: notes go below the end marker.
//! Tatterkite {3}
//! Artifact Creature — Scarecrow, 2/1
//!
//! Flying
//! This creature can't have counters put on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tatterkite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::OfPermanents {
            permanents: Objects::This,
            rule: PermanentRule::CantGetAnyCounters,
        },
        when: When::AsUsual,
    })])
    .card();
