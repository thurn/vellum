// Generated from the card store by `just card header`: notes go below the end marker.
//! Tusk and Whiskers {3}{G}{W}
//! Legendary Creature — Elephant Mouse Performer, 4/4
//!
//! Whenever you put an ability sticker on a creature, put a +1/+1 counter on that creature.
//! {2}{G}{W}, {T}: You get {TK}. You may put a sticker on a nonland permanent you own.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TuskAndWhiskers
    .abilities(&[
        Ability::triggered(&Trigger::puts_sticker(
            Players::You,
            Some(StickerKind::Ability),
            // A creature card in a graveyard is no creature (CR 109.2).
            vellum_card::Subject::A(Filter::All(&[
                Filter::InZone(Zone::Battlefield),
                creature(),
            ])),
        ))
        .effect(&Effect::AddCounters {
            objects: that_card(),
            kind: CounterKind::PlusOne,
            count: Amount::Fixed(1),
        }),
        Ability::activated(Cost::of(mana("{2}{G}{W}"), &[CostPart::TAP])).effect(&sequence(&[
            add_player_counters(you(), CounterKind::Ticket, 1),
            may_put_sticker(nonland_permanent_you_own()),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))]),
        Wording::of(1).joined(&[Join::Stop]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHEETS: &[SheetId] = &[SheetId::new(1)];
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("its owner can sticker a stolen creature, and art stickers give no counter")
            .at(1, P1, TurnStep::PrecombatMain)
            .hand(P1, &[Card::ActOfTreason])
            .battlefield(P1, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .battlefield(
                P0,
                &[
                    Card::TuskAndWhiskers,
                    Prop::GreenCreature,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(&[Card::ActOfTreason])
            .actions(&[
                THEM.casts(Card::ActOfTreason),
                THEM.targets(Prop::GreenCreature),
                Resolve,
                THEM.passes(),
                ME.activates(Card::TuskAndWhiskers, 1),
                Resolve,
                ME.picks_up_to(Prop::GreenCreature),
                ME.puts_sticker(0, 3),
                stack(0),
                THEM.pt(Prop::GreenCreature, 2, 2),
            ]),
        // The client shows this opponent's ticket counter from their badge in the phone pager.
        Scenario::new("an opponent keeps the ticket after an art sticker")
            .seats(3)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P1,
                &[
                    Card::TuskAndWhiskers,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .sticker_sheets(P1, SHEETS)
            .actions(&[
                THEM.activates(Card::TuskAndWhiskers, 1),
                Resolve,
                THEM.picks_up_to(Card::TuskAndWhiskers),
                THEM.puts_sticker(0, 3),
                THEM.player_counters(CounterKind::Ticket, 1),
            ]),
    ];
}
