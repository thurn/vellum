// Generated from the card store by `just card header`: notes go below the end marker.
//! Sensor Splicer {4}{W}
//! Creature — Phyrexian Artificer, 1/1
//!
//! When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token.
//! Golem creatures you control have vigilance.
// End of the generated card header.
// Provisional (unread 726f7c417d1b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sensor Splicer
static PHYREXIAN_GOLEM: CardDef = Token::PhyrexianGolemToken.card();

pub static CARD: CardDef = Printed::SensorSplicer
    .abilities(&[
        when_enters(&create_tokens(you(), &PHYREXIAN_GOLEM, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Golem),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOLEM]);
