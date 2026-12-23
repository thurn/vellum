// Generated from the card store by `just card header`: notes go below the end marker.
//! Belligerent Guest {2}{R}
//! Creature — Vampire, 3/2
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Whenever this creature deals combat damage to a player, create a Blood token. (It's an artifact
//! with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Phase draft 06bf7cd0a80b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::BelligerentGuest
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &BLOOD,
            1,
        )),
    ])
    .card()
    .creating(&[&BLOOD]);
