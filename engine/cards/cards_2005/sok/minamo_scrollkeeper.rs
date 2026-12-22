// Generated from the card store by `just card header`: notes go below the end marker.
//! Minamo Scrollkeeper {1}{U}
//! Creature — Human Wizard, 2/3
//!
//! Defender
//! Your maximum hand size is increased by one.
// End of the generated card header.
// Phase draft 3ec99651bba4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinamoScrollkeeper
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MaximumHandSize(HandSize::Plus(1)),
        when: When::AsUsual,
    })])
    .card();
