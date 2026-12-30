// Generated from the card store by `just card header`: notes go below the end marker.
//! Thief of Sanity {1}{U}{B}
//! Creature — Specter, 2/2
//!
//! Flying
//! Whenever this creature deals combat damage to a player, look at the top three cards of that
//! player's library, exile one of them face down, then put the rest into their graveyard. You may
//! cast that card for as long as it remains exiled, and mana of any type can be spent to cast that
//! spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_TOP_THREE: Objects = top_of_library(&Players::ThatPlayer, 3);

pub static CARD: CardDef = Printed::ThiefOfSanity
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            look_at(you(), THEIR_TOP_THREE),
            choose(you(), THEIR_TOP_THREE, Prompt::new(Purpose::Choose).most(1)),
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: those(),
                    viewer: you(),
                },
            )),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.any_mana(),
            ),
            put_into_graveyard(top_of_library(&Players::ThatPlayer, 2)),
        ])),
    ])
    .card();
