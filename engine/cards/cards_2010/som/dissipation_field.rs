// Generated from the card store by `just card header`: notes go below the end marker.
//! Dissipation Field {2}{U}{U}
//! Enchantment
//!
//! Whenever a permanent deals damage to you, return it to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::DissipationField
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to(
        Subject::A(Filter::InZone(Zone::Battlefield)),
        Players::You,
        false,
    ))
    .effect(&return_to_hand(that_card()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Dissipation Field returns Rod of Ruin after the Rod deals damage")
                .interaction(&[Card::RodOfRuin])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(
                    P0,
                    &[Card::RodOfRuin, Card::Wastes, Card::Wastes, Card::Wastes],
                )
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::DissipationField])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::activate(P0, Card::RodOfRuin, 0),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 19,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::RodOfRuin,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: Some(Card::RodOfRuin),
                        count: 1,
                    }),
                ]),
        ];
}
