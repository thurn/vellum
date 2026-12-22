// Generated from the card store by `just card header`: notes go below the end marker.
//! Trailblazer {2}{G}{G}
//! Instant
//!
//! Target creature can't be blocked this turn.
// End of the generated card header.
// Phase draft ff88eebe3d0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Trailblazer
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
