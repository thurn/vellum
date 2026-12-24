// Generated from the card store by `just card header`: notes go below the end marker.
//! Oscorp Research Team {3}{U}
//! Creature — Human Scientist, 1/5
//!
//! {6}{U}: Draw two cards.
// End of the generated card header.
// Provisional (unread 6322a1c6f7f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OscorpResearchTeam
    .abilities(&[Ability::activated(Cost::mana(mana("{6}{U}"))).effect(&draw(you(), 2))])
    .card();
