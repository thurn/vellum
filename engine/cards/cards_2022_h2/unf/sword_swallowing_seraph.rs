// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword-Swallowing Seraph {4}{W}{W}
//! Creature — Angel Performer, 4/4
//!
//! Flying, vigilance
//! When this creature enters, you may put a name sticker on a nonland permanent you own.
//! {1}{W}, {T}: Put a +1/+1 counter on another target creature with a name sticker on it. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WITH_NAME_STICKER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Stickered(Some(StickerKind::Name)),
]);

pub static CARD: CardDef = Printed::SwordSwallowingSeraph
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        when_enters(&may_put_sticker_of(
            StickerKind::Name,
            nonland_permanent_you_own(),
        )),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, WITH_NAME_STICKER).other())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1))
            .as_a_sorcery(),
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
                    Card::SwordSwallowingSeraph,
                    Prop::GreenCreature,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::Ticketomaton),
                Resolve,
                Resolve,
                ME.picks_up_to(Prop::GreenCreature),
                ME.puts_sticker(0, 3),
                ME.can_activate(Card::SwordSwallowingSeraph, false),
            ]),
        Scenario::new("a creature with a name sticker is a target")
            .interaction(&[Card::Ticketomaton])
            .hand(P0, &[Card::Ticketomaton, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[
                    Card::SwordSwallowingSeraph,
                    Prop::GreenCreature,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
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
                ME.activates(Card::SwordSwallowingSeraph, 1),
                Resolve,
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 1),
            ]),
    ];
}
