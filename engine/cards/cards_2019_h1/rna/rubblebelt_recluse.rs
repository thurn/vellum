// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubblebelt Recluse {4}{R}
//! Creature — Ogre Berserker, 6/5
//!
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft 9ec629900307: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubblebeltRecluse
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
