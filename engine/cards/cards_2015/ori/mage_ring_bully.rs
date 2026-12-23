// Generated from the card store by `just card header`: notes go below the end marker.
//! Mage-Ring Bully {1}{R}
//! Creature — Human Warrior, 2/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft 2709b03334c4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MageRingBully
    .abilities(&[
        Ability::prowess(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
