// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Smuggler {2}{R}
//! Creature — Goblin Rogue, 2/2
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! {T}: Another target creature with power 2 or less can't be blocked this turn.
// End of the generated card header.
// Phase draft 6cd5aaec6fc4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinSmuggler
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
            )
            .other(),
        )
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
