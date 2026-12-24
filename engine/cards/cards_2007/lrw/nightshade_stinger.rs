// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightshade Stinger {B}
//! Creature — Faerie Rogue, 1/1
//!
//! Flying
//! This creature can't block.
// End of the generated card header.
// Provisional (unread 0b66a49e9935, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightshadeStinger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
