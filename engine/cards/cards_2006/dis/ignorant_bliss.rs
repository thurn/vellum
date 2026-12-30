// Generated from the card store by `just card header`: notes go below the end marker.
//! Ignorant Bliss {1}{R}
//! Instant
//!
//! Exile all cards from your hand face down. At the beginning of the next end step, return those
//! cards to your hand, then draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IgnorantBliss
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
                hand_of(&Players::You),
            ))),
            // Not "those", so that the card is still drawn when the hand was empty.
            delay_with(1, Objects::ExiledThisWay),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[return_to_hand(carried_object()), draw(you(), 1)]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
