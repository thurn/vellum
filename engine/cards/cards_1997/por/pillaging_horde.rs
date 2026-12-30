// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillaging Horde {2}{R}{R}
//! Creature — Human Barbarian, 5/5
//!
//! When this creature enters, sacrifice it unless you discard a card at random.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PillagingHorde
    .abilities(&[when_enters(&unless(
        &sacrifice(this()),
        you(),
        Cost::of(ManaCost::NONE, &[CostPart::DiscardAtRandom(1)]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Discarding a card at random keeps the Horde")
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[Card::PillagingHorde, Card::Plains])
            .actions(&[
                ME.casts(Card::PillagingHorde),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(Card::PillagingHorde, 1),
                ME.has(Zone::Graveyard, Card::Plains, 1),
            ]),
        Scenario::new("Declining to discard sacrifices the Horde")
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[Card::PillagingHorde, Card::Plains])
            .actions(&[
                ME.casts(Card::PillagingHorde),
                Resolve,
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, Card::PillagingHorde, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
        Scenario::new("An empty hand cannot pay, so the Horde is sacrificed")
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[Card::PillagingHorde])
            .actions(&[
                ME.casts(Card::PillagingHorde),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, Card::PillagingHorde, 1),
            ]),
    ];
}
