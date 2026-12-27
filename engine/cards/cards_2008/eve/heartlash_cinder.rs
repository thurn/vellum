// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartlash Cinder {1}{R}
//! Creature — Elemental Warrior, 1/1
//!
//! Haste
//! Chroma — When this creature enters, it gets +X/+0 until end of turn, where X is the number of
//! red mana symbols in the mana costs of permanents you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of red mana symbols in the mana costs of permanents you control".
const SYMBOLS: Amount = Amount::ManaSymbols {
    objects: permanents(yours()),
    colors: Colors::RED,
};

pub static CARD: CardDef = Printed::HeartlashCinder
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(&SYMBOLS, &Amount::Fixed(0))],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Chroma")])
    .card();
