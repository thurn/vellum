// Generated from the card store by `just card header`: notes go below the end marker.
//! Umbra Stalker {4}{B}{B}{B}
//! Creature — Elemental, */*
//!
//! Chroma — Umbra Stalker's power and toughness are each equal to the number of black mana symbols
//! in the mana costs of cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of black mana symbols in the mana costs of cards in your graveyard".
const SYMBOLS: Amount = Amount::ManaSymbols {
    objects: cards_in(Zone::Graveyard, &Players::You, Filter::Any),
    colors: Colors::BLACK,
};

pub static CARD: CardDef = Printed::UmbraStalker
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&SYMBOLS, &SYMBOLS)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Chroma")])
    .card();
