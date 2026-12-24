// Generated from the card store by `just card header`: notes go below the end marker.
//! Windbrisk Raptor {5}{W}{W}
//! Creature — Bird, 5/7
//!
//! Flying
//! Attacking creatures you control have lifelink.
// End of the generated card header.
// Provisional (unread 3b9f015206e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindbriskRaptor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Attacking,
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
    })])
    .card();
