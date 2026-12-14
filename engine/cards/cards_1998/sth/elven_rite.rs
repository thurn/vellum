// Generated from the card store by `just card header`: notes go below the end marker.
//! Elven Rite {1}{G}
//! Sorcery
//!
//! Distribute two +1/+1 counters among one or two target creatures.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvenRite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&distribute_counters(CounterKind::PlusOne, 2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CREATURE_A: &str = Prop::GreenCreature;
    const CREATURE_B: &str = Prop::Flier;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Elven Rite puts two +1/+1 counters on one creature")
            .battlefield(P0, &[Card::Forest, Card::Forest, CREATURE_A, CREATURE_B])
            .hand(P0, &[Card::ElvenRite])
            .actions(&[
                ME.casts(Card::ElvenRite),
                ME.target_count(1),
                ME.targets(CREATURE_A),
                Resolve,
                ME.counters(CREATURE_A, CounterKind::PlusOne, 2),
                ME.counters(CREATURE_B, CounterKind::PlusOne, 0),
                ME.pt(CREATURE_A, 4, 4),
            ]),
        Scenario::new("Elven Rite puts one +1/+1 counter on each of two creatures")
            .battlefield(P0, &[Card::Forest, Card::Forest, CREATURE_A, CREATURE_B])
            .hand(P0, &[Card::ElvenRite])
            .actions(&[
                ME.casts(Card::ElvenRite),
                ME.target_count(2),
                ME.targets(CREATURE_A),
                Resolve,
                ME.counters(CREATURE_A, CounterKind::PlusOne, 1),
                ME.counters(CREATURE_B, CounterKind::PlusOne, 1),
                ME.pt(CREATURE_A, 3, 3),
                ME.pt(CREATURE_B, 4, 2),
            ]),
    ];
}
