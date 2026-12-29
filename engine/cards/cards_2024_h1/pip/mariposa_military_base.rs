// Generated from the card store by `just card header`: notes go below the end marker.
//! Mariposa Military Base
//! Land
//!
//! You may have this land enter tapped. If you do, you get two rad counters.
//! {T}: Add {C}.
//! {5}, {T}: Draw a card. This ability costs {1} less to activate for each rad counter you have.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MariposaMilitaryBase
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_for_counters(
            CounterKind::Rad,
            2,
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::PlayerCounters(Players::You, CounterKind::Rad))
            .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BASE: &str = Card::MariposaMilitaryBase;

    const fn rad(count: u8) -> Counters {
        Counters {
            kind: CounterKind::Rad,
            count,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Accepting the optional tapped entry gives two rad counters and puts the land in tapped.
        Scenario::new("Mariposa Military Base enters tapped for two rad counters")
            .hand(P0, &[BASE])
            .actions(&[
                ME.plays(BASE),
                ME.yes(),
                ME.controls(BASE, 1),
                ME.tapped(BASE, 1),
                ME.player_counters(CounterKind::Rad, 2),
            ]),
        // Declining enters untapped with no rad counters; drawing then costs the full {5}.
        Scenario::new("Declining Mariposa Military Base enters untapped with full draw cost")
            .battlefield(P0, &[Card::Island; 5])
            .hand(P0, &[BASE])
            .library(P0, &[Card::Island; 2])
            .actions(&[
                ME.plays(BASE),
                ME.no(),
                ME.controls(BASE, 1),
                ME.tapped(BASE, 0),
                ME.player_counters(CounterKind::Rad, 0),
                ME.activates(BASE, 2),
                Resolve,
                ME.tapped(Card::Island, 5),
                ME.has_cards(Zone::Hand, 1),
            ]),
        // With five rad counters, the draw ability costs {0} plus {T}.
        Scenario::new("Mariposa Military Base with five rad counters draws for zero mana")
            .battlefield(P0, &[BASE])
            .player_counters(P0, &[rad(5)])
            .library(P0, &[Card::Island; 2])
            .actions(&[
                ME.activates(BASE, 2),
                Resolve,
                ME.tapped(BASE, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
        // With six rad counters, the reduction floors at {0} and still draws for just {T}.
        Scenario::new("Mariposa Military Base with six rad counters draws for zero mana")
            .battlefield(P0, &[BASE])
            .player_counters(P0, &[rad(6)])
            .library(P0, &[Card::Island; 2])
            .actions(&[
                ME.activates(BASE, 2),
                Resolve,
                ME.tapped(BASE, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];
}
