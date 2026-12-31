// Generated from the card store by `just card header`: notes go below the end marker.
//! Strangleroot Geist {G}{G}
//! Creature — Spirit, 2/1
//!
//! Haste
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StranglerootGeist
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::undying()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Strangleroot Geist returns after Cower in Fear and is no longer shrunk")
                .interaction(&[Card::CowerInFear])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::StranglerootGeist])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
                .hand(P1, &[Card::CowerInFear])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P1, Card::CowerInFear),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::StranglerootGeist,
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::StranglerootGeist,
                        token: false,
                        power: 3,
                        toughness: 2,
                    }),
                ]),
        ];
}
