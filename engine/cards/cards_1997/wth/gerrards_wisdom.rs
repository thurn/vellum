// Generated from the card store by `just card header`: notes go below the end marker.
//! Gerrard's Wisdom {2}{W}{W}
//! Sorcery
//!
//! You gain 2 life for each card in your hand.
// End of the generated card header.
// Phase draft 64b89ad92100: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GerrardsWisdom
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(
            2,
            &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
        ),
    })])
    .card();
