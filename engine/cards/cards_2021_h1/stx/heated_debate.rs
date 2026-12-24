// Generated from the card store by `just card header`: notes go below the end marker.
//! Heated Debate {2}{R}
//! Instant
//!
//! This spell can't be countered. (This includes by the ward ability.)
//! Heated Debate deals 4 damage to target creature or planeswalker.
// End of the generated card header.
// Phase draft 1445e704fce4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeatedDebate
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .card();
