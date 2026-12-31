// Generated from the card store by `just card header`: notes go below the end marker.
//! Baaallerina {3}{U}
//! Creature — Sheep Performer, 3/3
//!
//! Flying
//! When this creature enters, you may put a name sticker on a nonland permanent you own.
//! {2}{U}: Another target creature with a name sticker on it gains flying until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WITH_NAME_STICKER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Stickered(Some(StickerKind::Name)),
]);

pub static CARD: CardDef = Printed::Baaallerina
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&may_put_sticker_of(
            StickerKind::Name,
            nonland_permanent_you_own(),
        )),
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .target(&TargetSpec::one(TargetKind::Permanent, WITH_NAME_STICKER).other())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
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
        Scenario::new("a creature with only an art sticker is no target")
            .interaction(&[Card::Ticketomaton])
            .hand(P0, &[Card::Ticketomaton, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[
                    Card::Baaallerina,
                    Prop::GreenCreature,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::Ticketomaton),
                Resolve,
                Resolve,
                ME.picks_up_to(Prop::GreenCreature),
                ME.puts_sticker(0, 3),
                ME.can_activate(Card::Baaallerina, false),
            ]),
        Scenario::new("a creature with a name sticker is a target")
            .interaction(&[Card::Ticketomaton])
            .hand(P0, &[Card::Ticketomaton, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[
                    Card::Baaallerina,
                    Prop::GreenCreature,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::Ticketomaton),
                Resolve,
                Resolve,
                ME.picks_up_to(Prop::GreenCreature),
                ME.puts_sticker(0, 0),
                ME.puts_words_after(0),
                ME.activates(Card::Baaallerina, 1),
                Resolve,
                stack(0),
            ]),
    ];
}
