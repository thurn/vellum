// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade Splicer {2}{W}
//! Creature — Phyrexian Human Artificer, 1/1
//!
//! When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token.
//! Golems you control have first strike.
// End of the generated card header.
// Provisional (unread 2f7b1ea9e040, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Blade Splicer
static PHYREXIAN_GOLEM: CardDef = Token::PhyrexianGolemToken.card();

pub static CARD: CardDef = Printed::BladeSplicer
    .abilities(&[
        when_enters(&create_tokens(you(), &PHYREXIAN_GOLEM, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Golem),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOLEM]);
