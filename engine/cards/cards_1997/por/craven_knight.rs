// Generated from the card store by `just card header`: notes go below the end marker.
//! Craven Knight {1}{B}
//! Creature — Human Knight, 2/2
//!
//! This creature can't block.
// End of the generated card header.
// Provisional (unread af565d45879f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CravenKnight
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
