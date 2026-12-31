// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimpse of Nature {G}
//! Sorcery
//!
//! Whenever you cast a creature spell this turn, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlimpseOfNature
    .abilities(&[
        Ability::spell().effect(&grant_trigger(1)),
        Ability::triggered(&Trigger::casts(Players::You, creature()).until(Duration::EndOfTurn))
            .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Glimpse of Nature draws as Benalish Knight is cast")
                .interaction(&[Card::BenalishKnight])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &["Forest", "Plains", "Plains", "Plains", "Plains"])
                .hand(
                    P0,
                    &["Glimpse of Nature", "Silvercoat Lion", "Silvercoat Lion"],
                )
                .library(P0, &["Island"; 20])
                .battlefield(P1, &["Plains", "Plains", "Plains"])
                .hand(P1, &["Benalish Knight"])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::cast(P0, "Glimpse of Nature"),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P0, "Silvercoat Lion"),
                    Action::cast(P1, "Benalish Knight"),
                    Action::cast(P0, "Silvercoat Lion"),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Glimpse of Nature"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Silvercoat Lion",
                        count: 2,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Benalish Knight",
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 2,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: None,
                        count: 0,
                    }),
                ]),
        ];
}
