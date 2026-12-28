// Generated from the card store by `just card header`: notes go below the end marker.
//! Grozoth {6}{U}{U}{U}
//! Creature — Leviathan, 9/9
//!
//! Defender (This creature can't attack.)
//! When this creature enters, you may search your library for any number of cards that have mana
//! value 9, reveal them, put them into your hand, then shuffle.
//! {4}: This creature loses defender until end of turn.
//! Transmute {1}{U}{U} ({1}{U}{U}, Discard this card: Search your library for a card with the same
//! mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a
//! sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Grozoth
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        when_enters(&may(
            you(),
            &Effect::Search {
                player: Players::You,
                filter: mana_value_is(9),
                count: Amount::Fixed(u8::MAX),
                found: Found::RevealToHand,
            },
        )),
        Ability::activated(Cost::mana(mana("{4}"))).effect(&modify(
            this(),
            &[Modification::LoseKeywords(Keywords::DEFENDER)],
            Duration::EndOfTurn,
        )),
        Ability::transmute(mana("{1}{U}{U}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
