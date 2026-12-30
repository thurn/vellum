// Generated from the card store by `just card header`: notes go below the end marker.
//! Judoon Enforcers {5}{R}{W}
//! Creature — Alien Rhino Soldier, 8/8
//!
//! Trample
//! No more than one creature can attack you each combat.
//! Suspend 6—{1}{R}{W} (Rather than cast this card from your hand, you may pay {1}{R}{W} and exile
//! it with six time counters on it. At the beginning of your upkeep, remove a time counter. When
//! the last is removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JudoonEnforcers
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::AttackLimitAgainst(Players::You, 1),
            when: When::AsUsual,
        }),
        Ability::suspend(6, mana("{1}{R}{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
