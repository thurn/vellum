// Generated from the card store by `just card header`: notes go below the end marker.
//! Three Wishes {1}{U}{U}
//! Instant
//!
//! Exile the top three cards of your library face down. You may look at those cards for as long as
//! they remain exiled. Until your next turn, you may play those cards. At the beginning of your
//! next upkeep, put any of those cards you didn't play into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThreeWishes
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: top_of_library(&Players::You, 3),
                    viewer: Players::You,
                },
            )),
            delay_with(1, those()),
            permit_cast(
                you(),
                those(),
                Duration::UntilYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&put_into_graveyard(Objects::Carried)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
