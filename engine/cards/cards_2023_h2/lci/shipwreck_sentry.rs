// Generated from the card store by `just card header`: notes go below the end marker.
//! Shipwreck Sentry {1}{U}
//! Creature — Human Pirate, 3/3
//!
//! Defender
//! As long as an artifact entered the battlefield under your control this turn, this creature can
//! attack as though it didn't have defender.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShipwreckSentry
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::ArtifactsEntered, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Shipwreck Sentry can attack after an artifact enters")
                .interaction(&[Card::DarksteelRelic])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::ShipwreckSentry])
                .hand(P0, &[Card::DarksteelRelic])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::DarksteelRelic),
                    Action::choose(P0, DecisionKind::Attacker, Card::ShipwreckSentry),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::DarksteelRelic,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::ShipwreckSentry,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::ShipwreckSentry,
                        count: 0,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 17,
                    }),
                ]),
        ];
}
