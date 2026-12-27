// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of the Lens {1}
//! Artifact Creature — Golem, 1/2
//!
//! You may look at face-down creatures you don't control any time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeperOfTheLens
    .abilities(&[Ability::rule_change(&RuleChange {
        players: you(),
        what: Governed::Player(PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN),
        when: When::AsUsual,
    })])
    .wordings(&[Wording::of(0).says_you_dont_control()])
    .card();
