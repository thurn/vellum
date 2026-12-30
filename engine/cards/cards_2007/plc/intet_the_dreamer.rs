// Generated from the card store by `just card header`: notes go below the end marker.
//! Intet, the Dreamer {3}{G}{U}{R}
//! Legendary Creature — Dragon, 6/6
//!
//! Flying
//! Whenever Intet deals combat damage to a player, you may pay {2}{U}. If you do, exile the top
//! card of your library face down. You may look at that card for as long as it remains exiled. You
//! may play that card without paying its mana cost for as long as Intet remains on the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntetTheDreamer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay(you(), mana("{2}{U}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    Effect::Keyword(&KeywordEffect::FaceDown(
                        FaceDownEffect::ExileFaceDownSeenBy {
                            cards: top_of_library(&you(), 1),
                            viewer: Players::You,
                        },
                    )),
                    permit_cast(
                        you(),
                        those(),
                        Duration::WhileSource(SourceBound::REMAINS),
                        CastTerms::PLAIN.free().played(),
                    ),
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
