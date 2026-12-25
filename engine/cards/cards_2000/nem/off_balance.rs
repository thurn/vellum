// Generated from the card store by `just card header`: notes go below the end marker.
//! Off Balance {W}
//! Instant
//!
//! Target creature can't attack or block this turn.
// End of the generated card header.
// Provisional (unread db072fda725c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OffBalance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Attack(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
