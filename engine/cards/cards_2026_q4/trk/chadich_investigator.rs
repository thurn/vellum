// Generated from the card store by `just card header`: notes go below the end marker.
//! Cha'DIch Investigator {4}{B}
//! Creature — Klingon Warrior, 4/4
//!
//! When this creature enters, create a 2/1 red Klingon Warrior creature token with haste.
// End of the generated card header.
// Provisional (unread 4b286b258b81, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Cha'DIch Investigator
static KLINGON_WARRIOR: CardDef = Token::KlingonWarriorToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::ChadichInvestigator
    .abilities(&[when_enters(&create_tokens(you(), &KLINGON_WARRIOR, 1))])
    .card()
    .creating(&[&KLINGON_WARRIOR]);
