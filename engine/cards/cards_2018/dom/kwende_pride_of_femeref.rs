// Generated from the card store by `just card header`: notes go below the end marker.
//! Kwende, Pride of Femeref {3}{W}
//! Legendary Creature — Human Knight, 2/2
//!
//! Double strike
//! Creatures you control with first strike have double strike.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KwendePrideOfFemeref
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Keywords(Keywords::FIRST_STRIKE),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
