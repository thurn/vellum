// Generated from the card store by `just card header`: notes go below the end marker.
//! Wizards of the _____ {2}{U}{U}
//! Creature — Human Wizard Performer, 3/1
//!
//! When this creature enters, you may put a name sticker on it, then look at the top X cards of
//! your library, where X is the number of unique vowels on that sticker. Put one of those cards
//! into your hand and the rest on the bottom of your library in any order. (The vowels are A, E, I,
//! O, U, and Y.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VOWELS: Amount = Amount::NameStickers {
    on: None,
    metric: NameMetric::UniqueVowels,
};

const NAME: StickerSpec = StickerSpec::of(StickerKind::Name);

pub static CARD: CardDef = Printed::WizardsOfThe
    .abilities(&[when_enters(&may_put_stickers(
        this(),
        &NAME,
        &[dig_looking(
            you(),
            VOWELS,
            taken_into_hand(1),
            LibraryRest::Bottom(LibraryOrder::Any),
        )],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Wrinkly", "Monkey" and "Shenanigans", then "Unassuming", "Gelatinous" and "Serpent", then
    /// "Sassy", "Gremlin" and "Blood".
    const WORDS: &[SheetId] = &[SheetId::new(31), SheetId::new(36), SheetId::new(34)];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Monkey's three vowels look at three cards and take one")
            .hand(P0, &[Card::WizardsOfThe, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .library(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::Flier,
                    Prop::GreenCreature,
                    Card::Island,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::WizardsOfThe),
                Resolve,
                Resolve,
                ME.puts_sticker(0, 1),
                ME.puts_words_after(0),
                ME.picks(Prop::GreenCreature),
                ME.has(Zone::Hand, Prop::GreenCreature, 1),
            ]),
        Scenario::new("a declined sticker takes no card")
            .hand(P0, &[Card::WizardsOfThe, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .library(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::Flier,
                    Prop::GreenCreature,
                    Card::Island,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::WizardsOfThe),
                Resolve,
                Resolve,
                ME.puts_no_sticker(),
                ME.has_cards(Zone::Library, 4),
            ]),
    ];
}
