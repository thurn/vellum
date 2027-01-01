// Generated from the card store by `just card header`: notes go below the end marker.
//! Greenbelt Rampager {G}
//! Creature — Elephant, 3/4
//!
//! When this creature enters, pay {E}{E} (two energy counters). If you can't, return this creature
//! to its owner's hand and you get {E}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreenbeltRampager
    .abilities(&[when_enters(&if_else(
        Condition::Compare(
            Amount::PlayerCounters(you(), CounterKind::Energy),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ),
        &Effect::Counters(CounterEffect::RemovePlayerCounters {
            player: you(),
            kind: Some(CounterKind::Energy),
            count: Amount::Fixed(2),
            up_to: false,
        }),
        &sequence(&[
            return_to_hand(this()),
            add_player_counters(you(), CounterKind::Energy, 1),
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Greenbelt Rampager returns with no energy and its controller gets one")
            .battlefield(P0, &[Card::Forest])
            .hand(P0, &[Card::GreenbeltRampager])
            .actions(&[
                ME.casts(Card::GreenbeltRampager),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Card::GreenbeltRampager, 1),
                ME.player_counters(CounterKind::Energy, 1),
            ]),
        Scenario::new("Greenbelt Rampager takes no part payment from one energy")
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Energy,
                    count: 1,
                }],
            )
            .battlefield(P0, &[Card::Forest])
            .hand(P0, &[Card::GreenbeltRampager])
            .actions(&[
                ME.casts(Card::GreenbeltRampager),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Card::GreenbeltRampager, 1),
                ME.player_counters(CounterKind::Energy, 2),
            ]),
        Scenario::new("Greenbelt Rampager pays exactly two energy without asking")
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Energy,
                    count: 2,
                }],
            )
            .battlefield(P0, &[Card::Forest])
            .hand(P0, &[Card::GreenbeltRampager])
            .actions(&[
                ME.casts(Card::GreenbeltRampager),
                Resolve,
                Resolve,
                ME.controls(Card::GreenbeltRampager, 1),
                ME.player_counters(CounterKind::Energy, 0),
            ]),
        Scenario::new("Greenbelt Rampager leaves the third energy")
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Energy,
                    count: 3,
                }],
            )
            .battlefield(P0, &[Card::Forest])
            .hand(P0, &[Card::GreenbeltRampager])
            .actions(&[
                ME.casts(Card::GreenbeltRampager),
                Resolve,
                Resolve,
                ME.controls(Card::GreenbeltRampager, 1),
                ME.player_counters(CounterKind::Energy, 1),
            ]),
        Scenario::new("A bounced Greenbelt Rampager still gives its controller one energy")
            .battlefield(P0, &[Card::Forest])
            .hand(P0, &[Card::GreenbeltRampager])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(Card::GreenbeltRampager),
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Removal),
                Resolve,
                ME.has(Zone::Hand, Card::GreenbeltRampager, 1),
                ME.player_counters(CounterKind::Energy, 1),
            ]),
    ];
}
