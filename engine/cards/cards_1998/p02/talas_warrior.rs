// Generated from the card store by `just card header`: notes go below the end marker.
//! Talas Warrior {1}{U}{U}
//! Creature — Human Pirate Warrior, 2/2
//!
//! This creature can't be blocked.
// End of the generated card header.
// Phase draft 2d4cc0e85df3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalasWarrior
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
