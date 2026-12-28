// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirri, Weatherlight Duelist {1}{G}{W}
//! Legendary Creature — Cat Warrior, 3/2
//!
//! First strike
//! Whenever Mirri attacks, each opponent can't block with more than one creature this combat.
//! As long as Mirri is tapped, no more than one creature can attack you each combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each opponent can't block with more than one creature this combat."
static ONE_BLOCKER: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::CombatLimit {
        attackers: None,
        blockers: Some(1),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::MirriWeatherlightDuelist
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .effect(&change_rule(&ONE_BLOCKER, Duration::EndOfCombat)),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::AttackLimitAgainst(Players::You, 1),
            when: When::AsUsual,
        })
        .only_if(&Condition::Is(this(), Filter::Tapped)),
    ])
    .card();
