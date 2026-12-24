// Generated from the card store by `just card header`: notes go below the end marker.
//! Trailblazer {2}{G}{G}
//! Instant
//!
//! Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread ff88eebe3d0c, rulings, ui): `just set debt` says what is left to settle.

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
