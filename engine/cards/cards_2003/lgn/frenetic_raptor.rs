// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenetic Raptor {5}{R}
//! Creature — Dinosaur Beast, 6/6
//!
//! Beasts can't block.
// End of the generated card header.
// Provisional (unread ca3fed43b1db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreneticRaptor
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(permanents(Filter::Subtype(Subtype::Beast))),
        when: When::Never,
    })])
    .card();
