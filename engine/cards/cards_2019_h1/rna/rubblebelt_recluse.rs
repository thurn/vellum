// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubblebelt Recluse {4}{R}
//! Creature — Ogre Berserker, 6/5
//!
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread 9ec629900307, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubblebeltRecluse
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
