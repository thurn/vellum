// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuo Ci, the Mocking Sage {1}{G}{G}
//! Legendary Creature — Human Advisor, 1/2
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Zuo Ci can't be blocked by creatures with horsemanship.
// End of the generated card header.
// Provisional (unread 1bd42ee27dc8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZuoCiTheMockingSage
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Keywords(Keywords::HORSEMANSHIP)),
    ))])
    .card();
