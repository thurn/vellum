// Generated from the card store by `just card header`: notes go below the end marker.
//! Spock, Logical Choice {3}{U}{U}
//! Legendary Creature — Vulcan Human Scientist, 3/5
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! {T}: Draw a card.
// End of the generated card header.
// Phase draft 809ba9a76159: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpockLogicalChoice
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::TAP).effect(&draw(you(), 1))])
    .card();
