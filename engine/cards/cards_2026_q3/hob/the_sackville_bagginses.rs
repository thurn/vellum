// Generated from the card store by `just card header`: notes go below the end marker.
//! The Sackville-Bagginses {1}{B}
//! Legendary Creature — Halfling Citizen, 2/2
//!
//! When The Sackville-Bagginses enter, you may sacrifice another creature or artifact. If you do,
//! draw a card and create a Treasure token.
//! Whenever you sacrifice a token, target opponent loses 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::TheSackvilleBagginses
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_another(
                    you(),
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::ARTIFACT),
                    ]),
                ),
            ),
            if_then(
                Condition::Did,
                &sequence(&[draw(you(), 1), create_tokens(you(), &TREASURE, 1)]),
            ),
        ])),
        Ability::triggered(
            &const { Trigger::sacrifices(Players::You, vellum_card::Subject::A(Filter::Token)) },
        )
        .target(&TargetSpec::opponent())
        .effect(&lose_life(target_player(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
