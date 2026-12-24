// Generated from the card store by `just card header`: notes go below the end marker.
//! Maul Splicer {6}{G}
//! Creature — Phyrexian Human Artificer, 1/1
//!
//! When this creature enters, create two 3/3 colorless Phyrexian Golem artifact creature tokens.
//! Golem creatures you control have trample.
// End of the generated card header.
// Provisional (unread 6c7df9456640, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Maul Splicer
static PHYREXIAN_GOLEM: CardDef = Token::PhyrexianGolemToken.card();

pub static CARD: CardDef = Printed::MaulSplicer
    .abilities(&[
        when_enters(&create_tokens(you(), &PHYREXIAN_GOLEM, 2)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Golem),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOLEM]);
