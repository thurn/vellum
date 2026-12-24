// Generated from the card store by `just card header`: notes go below the end marker.
//! Hideous Visage {2}{B}
//! Sorcery
//!
//! Creatures you control gain intimidate until end of turn. (Each of those creatures can't be
//! blocked except by artifact creatures and/or creatures that share a color with it.)
// End of the generated card header.
// Provisional (unread c07d4ceac5f7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HideousVisage
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::INTIMIDATE)],
        Duration::EndOfTurn,
    ))])
    .card();
