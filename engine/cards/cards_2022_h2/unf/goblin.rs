// Generated from the card store by `just card header`: notes go below the end marker.
//! _____ Goblin {2}{R}
//! Creature — Goblin Guest, 2/2
//!
//! When this creature enters, you may put a name sticker on it. Add {R} for each unique vowel on
//! that sticker. (The vowels are A, E, I, O, U, and Y.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VOWELS: Amount = Amount::NameStickers {
    on: None,
    metric: NameMetric::UniqueVowels,
};

const NAME: StickerSpec = StickerSpec::of(StickerKind::Name);

pub static CARD: CardDef = Printed::Goblin
    .abilities(&[when_enters(&may_put_stickers(
        this(),
        &NAME,
        &[add_mana_of_kind(you(), ManaColor::Red, VOWELS)],
    ))])
    .card();
