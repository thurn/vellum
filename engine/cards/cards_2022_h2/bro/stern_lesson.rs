// Generated from the card store by `just card header`: notes go below the end marker.
//! Stern Lesson {2}{U}
//! Instant
//!
//! Draw two cards, then discard a card. Create a tapped Powerstone token. (It's an artifact with
//! "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (unread e0422457080e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::SternLesson
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        discard(you(), 1),
        create_tapped_tokens(you(), &POWERSTONE, 1),
    ]))])
    .card()
    .creating(&[&POWERSTONE]);
