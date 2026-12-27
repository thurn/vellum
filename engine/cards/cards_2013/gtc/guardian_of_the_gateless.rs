// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of the Gateless {4}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! This creature can block any number of creatures.
//! Whenever this creature blocks, it gets +1/+1 until end of turn for each creature it's blocking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creatures this one is blocking.
const BLOCKED: Amount = Amount::Count(&permanents(Filter::All(&[
    creature(),
    Filter::InCombatWith(CombatSide::BlockedBy, &this()),
])));

pub static CARD: CardDef = Printed::GuardianOfTheGateless
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAnyNumber(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::BLOCKS).effect(&modify(
            this(),
            &[Modification::plus_pt_by(&BLOCKED, &BLOCKED)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
