// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramunap Excavator {2}{G}
//! Creature — Snake Cleric, 2/3
//!
//! You may play lands from your graveyard.
// End of the generated card header.
// Provisional (unread 1c847fc9759e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RamunapExcavator
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::PlayLandsFrom(Zone::Graveyard),
        when: When::AsUsual,
    })])
    .card();
