// Generated from the card store by `just card header`: notes go below the end marker.
//! Somberwald Beastmaster {6}{G}
//! Creature — Human Ranger, 1/1
//!
//! When this creature enters, create a 2/2 green Wolf creature token, a 3/3 green Beast creature
//! token, and a 4/4 green Beast creature token.
//! Creature tokens you control have deathtouch. (Any amount of damage they deal to a creature is
//! enough to destroy it.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Somberwald Beastmaster
static WOLF: CardDef = Token::WolfTokenG.card();
static BEAST: CardDef = Token::BeastTokenG33.card();
static BEAST_2: CardDef = unprinted_token(
    "Beast Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Beast]),
    Colors::GREEN,
    Some((4, 4)),
)
.card();

pub static CARD: CardDef = Printed::SomberwaldBeastmaster
    .abilities(&[
        when_enters(&create_tokens_together(
            you(),
            &[(&WOLF, 1), (&BEAST, 1), (&BEAST_2, 1)],
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
    ])
    .card()
    .creating(&[&WOLF, &BEAST, &BEAST_2]);
