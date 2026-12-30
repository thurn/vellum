// Generated from the card store by `just card header`: notes go below the end marker.
//! Crown-Hunter Hireling {4}{R}
//! Creature — Ogre Mercenary, 4/4
//!
//! When this creature enters, you become the monarch.
//! This creature can't attack unless defending player is the monarch.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrownHunterHireling
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Holds(
            Players::DefendingPlayer,
            PlayerDesignation::Monarch,
        ))),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
