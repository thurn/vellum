// Generated from the card store by `just card header`: notes go below the end marker.
//! Ezuri's Predation {5}{G}{G}{G}
//! Sorcery
//!
//! For each creature your opponents control, create a 4/4 green Phyrexian Beast creature token.
//! Each of those tokens fights a different one of those creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PHYREXIAN_BEAST: CardDef = unprinted_token(
    "Phyrexian Beast Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Phyrexian, Subtype::Beast]),
    Colors::GREEN,
    Some((4, 4)),
)
.card();

pub static CARD: CardDef = Printed::EzurisPredation
    .abilities(&[
        Ability::spell().effect(&Effect::Keyword(&KeywordEffect::FightPairedTokens {
            token: &PHYREXIAN_BEAST,
            against: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
        })),
    ])
    .card()
    .creating(&[&PHYREXIAN_BEAST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
