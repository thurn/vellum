// Generated from the card store by `just card header`: notes go below the end marker.
//! Alms Beast {2}{W}{B}
//! Creature — Beast, 6/6
//!
//! Creatures blocking or blocked by this creature have lifelink.
// End of the generated card header.
// Provisional (unread 67bde02881ef, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlmsBeast
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::InCombatWith(CombatSide::Either, &this()),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
    })])
    .card();
