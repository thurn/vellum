// Generated from the card store by `just card header`: notes go below the end marker.
//! Extract Power {5}{U}
//! Sorcery
//!
//! Look at the top card of each player's library, then exile those cards face down. You may play
//! them without paying their mana costs for as long as they remain exiled.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtractPower
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ExileFaceDownSeenBy {
                cards: top_of_library(&Players::EachPlayer, 1),
                viewer: Players::You,
            },
        )),
        permit_cast(
            you(),
            those(),
            Duration::Indefinite,
            CastTerms::PLAIN.played().free(),
        ),
    ]))])
    .card();
