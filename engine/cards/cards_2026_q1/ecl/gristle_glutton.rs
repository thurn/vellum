// Generated from the card store by `just card header`: notes go below the end marker.
//! Gristle Glutton {1}{R}
//! Creature — Goblin Scout, 1/3
//!
//! {T}, Blight 1: Discard a card. If you do, draw a card. (To blight 1, put a -1/-1 counter on a
//! creature you control.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GristleGlutton
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::blight(1)]))
            .effect(&sequence(&[
                discard(you(), 1),
                if_then(Condition::Did, &draw(you(), 1)),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GLUTTON: &str = Card::GristleGlutton;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Gristle Glutton does not draw with an empty hand even if blight kills it")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[])
            .permanents(
                P0,
                &[Permanent::new(GLUTTON).counters(CounterKind::MinusOne, 2)],
            )
            .library(P0, &[Card::Mountain])
            .actions(&[
                ME.has(Zone::Hand, Card::Mountain, 0),
                ME.activates(GLUTTON, 0),
                ME.has(Zone::Graveyard, GLUTTON, 1),
                advance_to(2, TurnStep::PostcombatMain),
                ME.has(Zone::Hand, Card::Mountain, 0),
            ]),
    ];
}
