// Generated from the card store by `just card header`: notes go below the end marker.
//! Wayward Swordtooth {2}{G}
//! Creature — Dinosaur, 5/5
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! You may play an additional land on each of your turns.
//! This creature can't attack or block unless you have the city's blessing.
// End of the generated card header.
// Provisional (unread 485598004f1b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaywardSwordtooth
    .keywords(Keywords::ASCEND)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Holds(
            Players::You,
            PlayerDesignation::CitysBlessing,
        ))),
    ])
    .card();
