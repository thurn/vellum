// Generated from the card store by `just card header`: notes go below the end marker.
//! Forbidding Spirit {1}{W}{W}
//! Creature — Spirit Cleric, 3/3
//!
//! When this creature enters, until your next turn, creatures can't attack you or planeswalkers you
//! control unless their controller pays {2} for each of those creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForbiddingSpirit
    .abilities(&[when_enters(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::AttackCostWithPlaneswalkers(ManaCost::generic(2)),
            when: When::AsUsual,
        },
        Duration::UntilYourNextTurn,
    ))])
    .card();
