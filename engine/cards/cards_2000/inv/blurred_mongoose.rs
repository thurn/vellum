// Generated from the card store by `just card header`: notes go below the end marker.
//! Blurred Mongoose {1}{G}
//! Creature — Mongoose, 2/1
//!
//! This spell can't be countered.
//! Shroud (This creature can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (unread 47abbbbae70e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlurredMongoose
    .keywords(Keywords::SHROUD)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::Counter(Objects::This),
        when: When::Never,
    })])
    .card();
