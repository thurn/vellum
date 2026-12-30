// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrologia {3}{B}{B}
//! Instant
//!
//! Cast this spell only during your end step.
//! As an additional cost to cast this spell, pay X life.
//! Draw X cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Necrologia
    .cast_only_if(&Condition::During {
        turn: Some(Players::You),
        point: TurnPoint::Step(TurnStep::End),
    })
    .additional_cost(&[CostPart::LifeX])
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::X,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Necrologia pays X life and draws X cards in your end step")
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .hand(P0, &[Card::Necrologia])
                .library(
                    P0,
                    &[Card::Island, Card::Island, Card::Island, Card::Island],
                )
                .actions(&[
                    advance_to(1, TurnStep::End),
                    ME.casts(Card::Necrologia),
                    ME.x(3),
                    Resolve,
                    ME.life(17),
                    ME.has_cards(Zone::Hand, 3),
                ]),
        ];
}
