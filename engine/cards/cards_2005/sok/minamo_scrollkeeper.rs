// Generated from the card store by `just card header`: notes go below the end marker.
//! Minamo Scrollkeeper {1}{U}
//! Creature — Human Wizard, 2/3
//!
//! Defender
//! Your maximum hand size is increased by one.
// End of the generated card header.
// Provisional (unread 3ec99651bba4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinamoScrollkeeper
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MaximumHandSize(HandSize::Plus(1)),
        when: When::AsUsual,
    })])
    .card();
