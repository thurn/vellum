// Generated from the card store by `just card header`: notes go below the end marker.
//! Hinterland Hermit {1}{R}
//! Creature — Human Werewolf, 2/1
//!
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Hinterland Scourge
//! Creature — Werewolf, 3/2
//!
//! This creature must be blocked if able.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HinterlandHermit,
    PrintedShape::HinterlandHermit,
    &[
        Printed::HinterlandHermit.abilities(&[werewolf_front()]),
        Printed::HinterlandScourge.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::MustBeBlocked(Objects::This),
                when: When::AsUsual,
            }),
            werewolf_back(),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hinterland Scourge must be blocked, and kills its blocker")
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(P0, &[Card::HinterlandHermit])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::Ornithopter])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, Card::HinterlandScourge),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::EndOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::HinterlandHermit,
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::HinterlandScourge,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::Ornithopter,
                        count: 0,
                    }),
                ]),
        ];
}
