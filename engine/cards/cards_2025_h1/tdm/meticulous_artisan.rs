// Generated from the card store by `just card header`: notes go below the end marker.
//! Meticulous Artisan {3}{R}
//! Creature — Djinn Artificer, 3/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread bdfcd4645532, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::MeticulousArtisan
    .abilities(&[
        Ability::prowess(),
        when_enters(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
