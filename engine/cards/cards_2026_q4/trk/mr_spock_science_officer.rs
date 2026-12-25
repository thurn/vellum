// Generated from the card store by `just card header`: notes go below the end marker.
//! Mr. Spock, Science Officer {2}{U}{U}
//! Legendary Creature — Vulcan Human Scientist, 2/4
//!
//! If you would draw a card, draw two cards instead.
// End of the generated card header.
// Provisional (unread d06046c8116e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MrSpockScienceOfficer
    .abilities(&[Ability::replacing(&Replacement::draws(Players::You)).effect(&draw(you(), 2))])
    .card();
