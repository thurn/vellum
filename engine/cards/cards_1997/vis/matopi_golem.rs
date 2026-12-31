// Generated from the card store by `just card header`: notes go below the end marker.
//! Matopi Golem {5}
//! Artifact Creature — Golem, 3/3
//!
//! {1}: Regenerate this creature. When it regenerates this way, put a -1/-1 counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MatopiGolem
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&regenerate_then(this(), 1)),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&add_counters(
            this(),
            CounterKind::MinusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Matopi Golem that regenerates from Doom Blade gets a -1/-1 counter")
                .interaction(&[Card::DoomBlade])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[Card::MatopiGolem, Card::Swamp, Card::Swamp, Card::Swamp],
                )
                .hand(P0, &[Card::DoomBlade])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::activate(P0, Card::MatopiGolem, 0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::DoomBlade),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::MatopiGolem,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::MatopiGolem,
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::MatopiGolem,
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                ]),
        ];
}
