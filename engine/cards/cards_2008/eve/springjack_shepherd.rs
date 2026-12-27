// Generated from the card store by `just card header`: notes go below the end marker.
//! Springjack Shepherd {3}{W}
//! Creature — Kithkin Wizard, 1/2
//!
//! Chroma — When this creature enters, create a 0/1 white Goat creature token for each white mana
//! symbol in the mana costs of permanents you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Springjack Shepherd
static GOAT: CardDef = Token::GoatToken.card();

/// "The number of white mana symbols in the mana costs of permanents you control".
const SYMBOLS: Amount = Amount::ManaSymbols {
    objects: permanents(yours()),
    colors: Colors::WHITE,
};

pub static CARD: CardDef = Printed::SpringjackShepherd
    .abilities(&[when_enters(&create_tokens_arriving(
        you(),
        &GOAT,
        SYMBOLS,
        Arrival::NONE,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Chroma")])
    .card()
    .creating(&[&GOAT]);
