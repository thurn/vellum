// Generated from the card store by `just card header`: notes go below the end marker.
//! Spock, Logical Choice {3}{U}{U}
//! Legendary Creature — Vulcan Human Scientist, 3/5
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! {T}: Draw a card.
// End of the generated card header.
// Provisional (unread 809ba9a76159, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpockLogicalChoice
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::TAP).effect(&draw(you(), 1))])
    .card();
