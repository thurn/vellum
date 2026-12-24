// Generated from the card store by `just card header`: notes go below the end marker.
//! Intimidation {2}{B}{B}{B}
//! Enchantment
//!
//! Creatures you control have fear. (They can't be blocked except by artifact creatures and/or
//! black creatures.)
// End of the generated card header.
// Provisional (unread 4fa501466b60, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Intimidation
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FEAR)],
    })])
    .card();
