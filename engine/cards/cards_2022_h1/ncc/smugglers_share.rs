// Generated from the card store by `just card header`: notes go below the end marker.
//! Smuggler's Share {2}{W}
//! Enchantment
//!
//! At the beginning of each end step, draw a card for each opponent who drew two or more cards this
//! turn, then create a Treasure token for each opponent who had two or more lands enter the
//! battlefield under their control this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::SmugglersShare
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(&sequence(
            &[
                Effect::Draw {
                    player: you(),
                    count: Amount::PlayersWho(
                        Players::EachOpponent,
                        &Condition::Compare(
                            Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
                            Comparison::AtLeast,
                            Amount::Fixed(2),
                        ),
                    ),
                },
                create_tokens_arriving(
                    you(),
                    &TREASURE,
                    Amount::PlayersWho(
                        Players::EachOpponent,
                        &Condition::Compare(
                            Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
                            Comparison::AtLeast,
                            Amount::Fixed(2),
                        ),
                    ),
                    Arrival::NONE,
                ),
            ],
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
