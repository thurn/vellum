// Generated from the card store by `just card header`: notes go below the end marker.
//! Malevolent Witchkite {4}{B}{B}
//! Creature — Dragon Warlock, 5/4
//!
//! Flying
//! When this creature enters, sacrifice any number of artifacts, enchantments, and/or tokens, then
//! draw that many cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FODDER: Objects = permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::ENCHANTMENT),
        Filter::Token,
    ]),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::MalevolentWitchkite
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        choose_any_number(you(), FODDER, Prompt::new(Purpose::Sacrifice)),
        sacrifice(those()),
        Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
    ]))])
    .card();
