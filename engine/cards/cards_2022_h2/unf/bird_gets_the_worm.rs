// Generated from the card store by `just card header`: notes go below the end marker.
//! _____ Bird Gets the Worm {3}{W}{W}
//! Creature — Bird Guest, 2/4
//!
//! Flying
//! When this creature enters, you may put a name sticker on it. You gain X life, where X is the
//! number of unique vowels on that sticker. (The vowels are A, E, I, O, U, and Y.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VOWELS: Amount = Amount::NameStickers {
    on: None,
    metric: NameMetric::UniqueVowels,
};

const NAME: StickerSpec = StickerSpec::of(StickerKind::Name);

pub static CARD: CardDef = Printed::BirdGetsTheWorm
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&may_put_stickers(
        this(),
        &NAME,
        &[Effect::GainLife {
            player: you(),
            amount: VOWELS,
        }],
    ))
    .where_x()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Wrinkly", "Monkey" and "Shenanigans", then "Unassuming", "Gelatinous" and "Serpent", then
    /// "Sassy", "Gremlin" and "Blood".
    const WORDS: &[SheetId] = &[SheetId::new(31), SheetId::new(36), SheetId::new(34)];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Y is a vowel: Wrinkly gains 2 life")
            .hand(P0, &[Card::BirdGetsTheWorm, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::BirdGetsTheWorm),
                Resolve,
                Resolve,
                ME.puts_sticker(0, 0),
                ME.puts_words_after(0),
                ME.life(22),
            ]),
        Scenario::new("a vowel printed twice counts once")
            .hand(P0, &[Card::BirdGetsTheWorm, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::BirdGetsTheWorm),
                Resolve,
                Resolve,
                ME.puts_sticker(2, 0),
                ME.puts_words_after(0),
                ME.life(22),
            ]),
        Scenario::new("a declined sticker gains no life")
            .hand(P0, &[Card::BirdGetsTheWorm, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::BirdGetsTheWorm),
                Resolve,
                Resolve,
                ME.puts_no_sticker(),
                ME.life(20),
            ]),
    ];
}
