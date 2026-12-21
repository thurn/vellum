// Generated from the card store by `just card header`: notes go below the end marker.
//! Aeromunculus {1}{G}{U}
//! Creature — Homunculus Mutant, 2/3
//!
//! Flying
//! {2}{G}{U}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aeromunculus
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}{U}"))).effect(&Effect::Adapt(1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MUTANT: &str = Card::Aeromunculus;
    const ADAPT: Action = ME.activates(MUTANT, 0);
    const ONE: Action = ME.counters(MUTANT, CounterKind::PlusOne, 1);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Aeromunculus can adapt again if the Hexmage removes its counter in response",
        )
        .interaction(&[Card::VampireHexmage])
        .battlefield(
            P0,
            &[
                MUTANT,
                Card::VampireHexmage,
                Card::Forest,
                Card::Forest,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .actions(&[
            ADAPT,
            Resolve,
            ONE,
            ADAPT,
            ME.activates(Card::VampireHexmage, 0),
            ME.targets(MUTANT),
            Resolve,
            ME.counters(MUTANT, CounterKind::PlusOne, 0),
            Resolve,
            ONE,
        ]),
        Scenario::new("Battlegrowth in response keeps adapt from adding a second counter")
            .interaction(&[Card::Battlegrowth])
            .battlefield(
                P0,
                &[
                    MUTANT,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::Battlegrowth])
            .actions(&[
                ADAPT,
                ME.casts(Card::Battlegrowth),
                Resolve,
                ONE,
                Resolve,
                ONE,
            ]),
    ];
}
