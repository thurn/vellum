// Generated from the card store by `just card header`: notes go below the end marker.
//! Azusa, Lost but Seeking {2}{G}
//! Legendary Creature — Human Monk, 1/2
//!
//! You may play two additional lands on each of your turns.
// End of the generated card header.
// Provisional (unread 7b4ba8220065, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzusaLostButSeeking
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::ExtraLandPlays(2),
        when: When::AsUsual,
    })])
    .card();
