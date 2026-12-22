// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuo Ci, the Mocking Sage {1}{G}{G}
//! Legendary Creature — Human Advisor, 1/2
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Zuo Ci can't be blocked by creatures with horsemanship.
// End of the generated card header.
// Phase draft 1bd42ee27dc8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZuoCiTheMockingSage
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Keywords(Keywords::HORSEMANSHIP)),
    ))])
    .card();
