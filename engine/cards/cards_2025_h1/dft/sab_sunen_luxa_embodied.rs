// Generated from the card store by `just card header`: notes go below the end marker.
//! Sab-Sunen, Luxa Embodied {3}{G}{U}
//! Legendary Creature — God, 6/6
//!
//! Reach, trample, indestructible
//! Sab-Sunen can't attack or block unless it has an even number of counters on it. (Zero is even.)
//! At the beginning of your first main phase, put a +1/+1 counter on Sab-Sunen. Then if it has an
//! odd number of counters on it, draw two cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The number of counters of every kind on Sab-Sunen.
const COUNTERS: Amount = Amount::AllCounters(&Objects::This);

/// "An even number of counters": twice the half, rounded down, is the whole. Zero is even.
const EVEN: Condition = Condition::Compare(
    COUNTERS,
    Comparison::Equal,
    Amount::Times(
        2,
        &Amount::DividedBy {
            of: &COUNTERS,
            by: 2,
        },
    ),
);

pub static CARD: CardDef = Printed::SabSunenLuxaEmbodied
    .keywords(
        Keywords::INDESTRUCTIBLE
            .union(Keywords::REACH)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&EVEN)),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                if_then(Condition::Not(&EVEN), &draw(you(), 2)),
            ]),
        ),
    ])
    .card();
