// Generated from the card store by `just card header`: notes go below the end marker.
//! Infiltrate {U}
//! Instant
//!
//! Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 907b94f5b740, rulings, ui): `just set debt` says what is left to settle.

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
