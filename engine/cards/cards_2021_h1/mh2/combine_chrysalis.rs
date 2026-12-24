// Generated from the card store by `just card header`: notes go below the end marker.
//! Combine Chrysalis {G}{U}
//! Artifact
//!
//! Creature tokens you control have flying.
//! {2}{G}{U}, {T}, Sacrifice a token: Create a 4/4 green Beast creature token. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (unread 6908502e637f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Combine Chrysalis
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::CombineChrysalis
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::activated(Cost::of(
            mana("{2}{G}{U}"),
            &[CostPart::TAP, CostPart::sacrifice(Filter::Token)],
        ))
        .as_a_sorcery()
        .effect(&create_tokens(you(), &BEAST, 1)),
    ])
    .card()
    .creating(&[&BEAST]);
