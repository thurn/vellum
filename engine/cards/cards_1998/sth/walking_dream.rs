// Generated from the card store by `just card header`: notes go below the end marker.
//! Walking Dream {3}{U}
//! Creature — Illusion, 3/3
//!
//! This creature can't be blocked.
//! This creature doesn't untap during your untap step if an opponent controls two or more
//! creatures.
// End of the generated card header.

use crate::prelude::*;

/// "An opponent controls two or more creatures": one opponent alone.
const TWO_CREATURES: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    ),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::WalkingDream
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        })
        .only_if(&TWO_CREATURES),
    ])
    .card();
