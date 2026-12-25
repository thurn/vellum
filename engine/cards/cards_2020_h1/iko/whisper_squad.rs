// Generated from the card store by `just card header`: notes go below the end marker.
//! Whisper Squad {B}
//! Creature — Human Soldier, 1/1
//!
//! {1}{B}: Search your library for a card named Whisper Squad, put it onto the battlefield tapped,
//! then shuffle.
// End of the generated card header.
// Provisional (unread 37569189742e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhisperSquad
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&search(
            you(),
            Filter::Named("Whisper Squad"),
            Found::OntoBattlefieldTapped,
        )),
    ])
    .card();
