// Generated from the card store by `just card header`: notes go below the end marker.
//! Primalcrux {G}{G}{G}{G}{G}{G}
//! Creature — Elemental, */*
//!
//! Trample
//! Chroma — This creature's power and toughness are each equal to the number of green mana symbols
//! in the mana costs of permanents you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of green mana symbols in the mana costs of permanents you control".
const SYMBOLS: Amount = Amount::ManaSymbols {
    objects: permanents(yours()),
    colors: Colors::GREEN,
};

pub static CARD: CardDef = Printed::Primalcrux
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&SYMBOLS, &SYMBOLS)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Chroma")])
    .card();
