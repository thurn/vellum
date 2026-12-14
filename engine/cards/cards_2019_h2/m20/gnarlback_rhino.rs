// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnarlback Rhino {2}{G}{G}
//! Creature — Rhino, 4/4
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Whenever you cast a spell that targets this creature, draw a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnarlbackRhino
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this())).effect(&draw(you(), 1)),
    ])
    .card();
