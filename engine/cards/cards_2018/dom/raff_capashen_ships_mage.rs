// Generated from the card store by `just card header`: notes go below the end marker.
//! Raff Capashen, Ship's Mage {2}{W}{U}
//! Legendary Creature — Human Wizard, 3/3
//!
//! Flash
//! Flying
//! You may cast historic spells as though they had flash. (Artifacts, legendaries, and Sagas are
//! historic.)
// End of the generated card header.
// Provisional (unread 5bc8b8e534a6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaffCapashenShipsMage
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::Historic),
        when: When::AsInstant,
    })])
    .card();
