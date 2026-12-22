// Generated from the card store by `just card header`: notes go below the end marker.
//! Infiltrate {U}
//! Instant
//!
//! Target creature can't be blocked this turn.
// End of the generated card header.
// Phase draft 907b94f5b740: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Infiltrate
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
