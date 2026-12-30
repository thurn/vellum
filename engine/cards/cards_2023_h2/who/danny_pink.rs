// Generated from the card store by `just card header`: notes go below the end marker.
//! Danny Pink {3}{U}
//! Legendary Creature — Human Soldier Advisor, 4/3
//!
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! Creatures you control have "Whenever one or more counters are put on this creature for the first
//! time each turn, draw a card."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::DannyPink
    .abilities(&[
        Ability::mentor(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&const { Trigger::counters_put(None, Subject::This).batched() })
            .only_if(&Condition::FirstCountersThisTurn(Objects::TriggeredOn))
            .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DANNY: &str = Card::DannyPink;
    const GROWTH: &str = Card::Battlegrowth;
    const WORKER: &str = Card::ArcboundWorker;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only the first counters put on each creature in a turn draw a card")
            .interaction(&[GROWTH])
            .battlefield(
                P0,
                &[
                    DANNY,
                    Prop::Vanilla,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[GROWTH, GROWTH, GROWTH])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(GROWTH),
                ME.targets(Prop::Vanilla),
                Resolve,
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
                ME.casts(GROWTH),
                ME.targets(Prop::Vanilla),
                Resolve,
                stack(0),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.casts(GROWTH),
                ME.targets(DANNY),
                Resolve,
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 2),
            ]),
        Scenario::new("A creature that enters with a counter draws a card")
            .interaction(&[WORKER])
            .battlefield(P0, &[DANNY, Card::Forest])
            .hand(P0, &[WORKER])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(WORKER),
                Resolve,
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
    ];
}
