// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolf in _____ Clothing {3}{B}
//! Creature — Wolf Guest, 2/3
//!
//! When this creature enters, you may put a name sticker on it. When you do, up to X target
//! creatures each get -1/-1 until end of turn, where X is the number of unique vowels on that
//! sticker. (The vowels are A, E, I, O, U, and Y.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VOWELS: Amount = Amount::NameStickers {
    on: None,
    metric: NameMetric::UniqueVowels,
};

const NAME: StickerSpec = StickerSpec::of(StickerKind::Name);

pub static CARD: CardDef = Printed::WolfInClothing
    .abilities(&[
        when_enters(&may_put_stickers(
            this(),
            &NAME,
            &[Effect::Reflexive {
                condition: Some(Condition::Did),
                ability: AbilityIx::new(1),
                carrying: Some(&VOWELS),
                object: None,
            }],
        )),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_carried(
                TargetKind::Permanent,
                creature(),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Wrinkly", "Monkey" and "Shenanigans", then "Unassuming", "Gelatinous" and "Serpent", then
    /// "Sassy", "Gremlin" and "Blood".
    const WORDS: &[SheetId] = &[SheetId::new(31), SheetId::new(36), SheetId::new(34)];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Sassy has two different vowels, so at most two creatures shrink")
            .hand(P0, &[Card::WolfInClothing, Prop::ColorlessCreature])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(
                P1,
                &[Prop::Vanilla, Prop::Vanilla, Prop::Vanilla, Prop::Vanilla],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::WolfInClothing),
                Resolve,
                Resolve,
                ME.puts_sticker(2, 0),
                ME.puts_words_after(0),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 2),
            ]),
        Scenario::new("a declined sticker makes no reflexive ability")
            .hand(P0, &[Card::WolfInClothing, Prop::ColorlessCreature])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(
                P1,
                &[Prop::Vanilla, Prop::Vanilla, Prop::Vanilla, Prop::Vanilla],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::WolfInClothing),
                Resolve,
                Resolve,
                ME.puts_no_sticker(),
                stack(0),
                THEM.has(Zone::Battlefield, Prop::Vanilla, 4),
            ]),
    ];
}
