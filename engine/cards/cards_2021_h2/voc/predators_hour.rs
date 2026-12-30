// Generated from the card store by `just card header`: notes go below the end marker.
//! Predators' Hour {1}{B}
//! Sorcery
//!
//! Until end of turn, creatures you control gain menace and "Whenever this creature deals combat
//! damage to a player, exile the top card of that player's library face down. You may look at and
//! play that card for as long as it remains exiled, and you may spend mana as though it were mana
//! of any color to cast that spell."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredatorsHour
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[creature(), yours()])),
        &[
            Modification::AddKeywords(Keywords::MENACE),
            Modification::grant(0),
        ],
        Duration::EndOfTurn,
    ))])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: top_of_library(&Players::ThatPlayer, 1),
                    viewer: you(),
                },
            )),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_color(),
            ),
        ])),
    ])
    .card();
