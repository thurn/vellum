// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Jar {3}{U}{U}
//! Creature — Human Wizard, 3/3
//!
//! {T}, Sacrifice this creature: Each player exiles all cards from their hand face down and draws
//! seven cards. At the beginning of the next end step, each player discards their hand and returns
//! to their hand each card they exiled this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheJar
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[
                Effect::Keyword(&KeywordEffect::FaceDown(
                    FaceDownEffect::ExileFaceDownLinked(hand_of(&Players::EachPlayer)),
                )),
                draw(Players::EachPlayer, 7),
                delay(1),
            ]),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                discard_cards(hand_of(&Players::EachPlayer)),
                return_to_hand(exiled_with_this()),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
