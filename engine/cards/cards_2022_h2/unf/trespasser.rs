// Generated from the card store by `just card header`: notes go below the end marker.
//! _____ _____ _____ Trespasser {1}{U}
//! Creature — Human Rogue Guest, 2/1
//!
//! When this creature enters, you may put a name sticker on it.
//! {3}{U}: This creature gets +1/+0 until end of turn for each name sticker on it. It can't be
//! blocked this turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NAMES: Amount = Amount::NameStickers {
    on: Some(&this()),
    metric: NameMetric::Count,
};

pub static CARD: CardDef = Printed::Trespasser
    .abilities(&[
        when_enters(&may_put_sticker_of(StickerKind::Name, this())),
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&sequence(&[
            modify(
                this(),
                &[Modification::plus_pt_by(&NAMES, &Amount::Fixed(0))],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Wrinkly", "Monkey" and "Shenanigans", then "Unassuming", "Gelatinous" and "Serpent", then
    /// "Sassy", "Gremlin" and "Blood".
    const WORDS: &[SheetId] = &[SheetId::new(31), SheetId::new(36), SheetId::new(34)];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("each name sticker gives +1/+0")
            .hand(P0, &[Card::Trespasser, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::Trespasser),
                Resolve,
                Resolve,
                ME.puts_sticker(0, 0),
                ME.puts_words_after(0),
                ME.activates(Card::Trespasser, 1),
                Resolve,
                ME.pt(Card::Trespasser, 3, 1),
            ]),
        Scenario::new("it can be activated with no name sticker")
            .hand(P0, &[Card::Trespasser, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::Trespasser),
                Resolve,
                Resolve,
                ME.puts_no_sticker(),
                ME.activates(Card::Trespasser, 1),
                Resolve,
                ME.pt(Card::Trespasser, 2, 1),
            ]),
    ];
}
