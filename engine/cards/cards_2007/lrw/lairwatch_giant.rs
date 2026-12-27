// Generated from the card store by `just card header`: notes go below the end marker.
//! Lairwatch Giant {5}{W}
//! Creature — Giant Warrior, 5/3
//!
//! This creature can block an additional creature each combat.
//! Whenever this creature blocks two or more creatures, it gains first strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creatures it's blocking.
const BLOCKED: Objects = permanents(Filter::All(&[
    creature(),
    Filter::InCombatWith(CombatSide::BlockedBy, &Objects::This),
]));

pub static CARD: CardDef = Printed::LairwatchGiant
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(Objects::This, 1),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::BLOCKS)
            .triggers_while(&Condition::Compare(
                Amount::Count(&BLOCKED),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&modify(
                this(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
