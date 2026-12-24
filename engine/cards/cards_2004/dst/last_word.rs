// Generated from the card store by `just card header`: notes go below the end marker.
//! Last Word {2}{U}{U}
//! Instant
//!
//! This spell can't be countered.
//! Counter target spell.
// End of the generated card header.
// Phase draft ab7985f73a54: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LastWord
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
    ])
    .card();
