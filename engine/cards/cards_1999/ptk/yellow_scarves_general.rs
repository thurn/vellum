// Generated from the card store by `just card header`: notes go below the end marker.
//! Yellow Scarves General {3}{R}
//! Creature — Human Soldier, 2/2
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! This creature can't block.
// End of the generated card header.
// Provisional (unread c39eb316ea62, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YellowScarvesGeneral
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
