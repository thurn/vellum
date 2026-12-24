// Generated from the card store by `just card header`: notes go below the end marker.
//! Subterranean Scout {1}{R}
//! Creature — Goblin Scout, 2/1
//!
//! When this creature enters, target creature with power 2 or less can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 913abed1df84, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SubterraneanScout
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
