// Generated from the card store by `just card header`: notes go below the end marker.
//! Park Bleater {2}{W}
//! Creature — Goat Employee, 2/2
//!
//! Whenever another creature you own enters, you get {TK}.
//! {W}, {T}: You may put a sticker on a creature you own that entered this turn.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParkBleater
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::Another(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Owned(&Players::You),
            ])),
        ))
        .effect(&add_player_counters(you(), CounterKind::Ticket, 1)),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP])).effect(&may_put_sticker(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Owned(&Players::You),
                Filter::EnteredThisTurn,
            ])),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHEETS: &[SheetId] = &[SheetId::new(1)];
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature that entered this turn gives a ticket and can take a sticker")
            .hand(P0, &[Prop::Vanilla])
            .battlefield(
                P0,
                &[
                    Card::ParkBleater,
                    Card::Plains,
                    Card::Forest,
                    Card::Island,
                    Card::Mountain,
                ],
            )
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.player_counters(CounterKind::Ticket, 1),
                ME.activates(Card::ParkBleater, 1),
                Resolve,
                ME.picks_up_to(Prop::Vanilla),
                ME.puts_sticker(0, 3),
                stack(0),
            ]),
        Scenario::new("an opponent's new creature gives no ticket and no sticker")
            .at(1, P0, TurnStep::PostcombatMain)
            .hand(P1, &[Prop::Vanilla])
            .battlefield(P1, &[Card::Island, Card::Island])
            .battlefield(P0, &[Card::ParkBleater, Card::Plains])
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::Vanilla),
                Resolve,
                stack(0),
                THEM.passes(),
                ME.activates(Card::ParkBleater, 1),
                stack(0),
                ME.player_counters(CounterKind::Ticket, 0),
            ]),
    ];
}
