// Generated from the card store by `just card header`: notes go below the end marker.
//! Guinan, Ancient Advisor {2}{W}
//! Legendary Creature — El-Aurian Advisor, 1/4
//!
//! {1}, {T}: Put a +1/+1 counter on each creature you control that entered this turn. If you put
//! two or more +1/+1 counters on creatures this way, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuinanAncientAdvisor
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&sequence(&[
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::EnteredThisTurn,
                ])),
                CounterKind::PlusOne,
                1,
            ),
            if_then(
                Condition::Compare(Amount::ThatMany, Comparison::AtLeast, Amount::Fixed(2)),
                &draw(you(), 1),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GUINAN: &str = Card::GuinanAncientAdvisor;
    const RAISE: &str = Card::RaiseTheAlarm;

    pub const SCENARIOS: &[Scenario] = &[
        // Two Soldiers are one token stack in the `Large` layout, and each gets a counter.
        Scenario::new("Guinan counts the counter on each of two new tokens")
            .interaction(&[RAISE])
            .permanents(P0, &[Permanent::new(GUINAN)])
            .battlefield(P0, &[Card::Plains; 3])
            .hand(P0, &[RAISE])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.casts(RAISE),
                Resolve,
                ME.activates(GUINAN, 0),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
    ];
}
