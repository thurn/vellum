// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinsbaile Cavalier {3}{W}
//! Creature — Kithkin Knight, 2/2
//!
//! Knight creatures you control have double strike.
// End of the generated card header.
// Provisional (unread 26e3e7522577, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KinsbaileCavalier
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Knight),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
