// Generated from the card store by `just card header`: notes go below the end marker.
//! Glass-Cast Heart {2}{B}
//! Artifact
//!
//! Whenever one or more Vampires you control attack, create a Blood token. (It's an artifact with
//! "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
//! {B}, {T}, Pay 1 life: Create a 1/1 white and black Vampire creature token with lifelink.
//! {B}{B}, {T}, Sacrifice this artifact and thirteen Blood tokens: Each opponent loses 13 life and
//! you gain 13 life.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

static VAMPIRE: CardDef = Token::VampireTokenWb.keywords(Keywords::LIFELINK).card();

const BLOOD_TOKENS: Filter = Filter::All(&[Filter::Subtype(Subtype::Blood), Filter::Token]);

pub static CARD: CardDef = Printed::GlassCastHeart
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::attack_with(
                    Players::You,
                    Filter::Subtype(Subtype::Vampire),
                    Declared::at_least(1),
                )
            },
        )
        .effect(&create_tokens(you(), &BLOOD, 1)),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP, CostPart::Life(1)]))
            .effect(&create_tokens(you(), &VAMPIRE, 1)),
        Ability::activated(Cost::of(
            mana("{B}{B}"),
            &[
                CostPart::TAP,
                CostPart::SACRIFICE,
                CostPart::sacrifice_n(BLOOD_TOKENS, 13),
            ],
        ))
        .effect(&sequence(&[
            lose_life(each_opponent(), 13),
            gain_life(you(), 13),
        ])),
    ])
    .card()
    .creating(&[&VAMPIRE, &BLOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
