// Generated from the card store by `just card header`: notes go below the end marker.
//! _____-o-saurus {4}{G}{G}
//! Creature — Alien Dinosaur, 3/3
//!
//! Trample
//! When this creature enters, you may put a name sticker on it. Put a +1/+1 counter on it for each
//! unique vowel on that sticker. (The vowels are A, E, I, O, U, and Y.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VOWELS: Amount = Amount::NameStickers {
    on: None,
    metric: NameMetric::UniqueVowels,
};

const NAME: StickerSpec = StickerSpec::of(StickerKind::Name);

pub static CARD: CardDef = Printed::OSaurus
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&may_put_stickers(
        this(),
        &NAME,
        &[Effect::AddCounters {
            objects: this(),
            count: VOWELS,
            kind: CounterKind::PlusOne,
        }],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Wrinkly", "Monkey" and "Shenanigans", then "Unassuming", "Gelatinous" and "Serpent", then
    /// "Sassy", "Gremlin" and "Blood".
    const WORDS: &[SheetId] = &[SheetId::new(31), SheetId::new(36), SheetId::new(34)];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Shenanigans has three different vowels in four places")
            .hand(P0, &[Card::OSaurus, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::OSaurus),
                Resolve,
                Resolve,
                ME.puts_sticker(0, 2),
                ME.puts_words_after(0),
                ME.counters(Card::OSaurus, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("a declined sticker puts no counter on it")
            .hand(P0, &[Card::OSaurus, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::OSaurus),
                Resolve,
                Resolve,
                ME.puts_no_sticker(),
                ME.counters(Card::OSaurus, CounterKind::PlusOne, 0),
            ]),
    ];
}
