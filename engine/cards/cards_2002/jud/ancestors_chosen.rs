// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestor's Chosen {5}{W}{W}
//! Creature — Human Cleric, 4/4
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! When this creature enters, you gain 1 life for each card in your graveyard.
// End of the generated card header.
// Provisional (unread f912efc001cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestorsChosen
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&cards_in(Zone::Graveyard, &Players::You, Filter::Any)),
    })])
    .card();
