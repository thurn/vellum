// Generated from the card store by `just card header`: notes go below the end marker.
//! Fountain Watch {3}{W}{W}
//! Creature — Human Cleric, 2/4
//!
//! Artifacts and enchantments you control have shroud. (They can't be the targets of spells or
//! abilities.)
// End of the generated card header.
// Provisional (unread 7c79857c139a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FountainWatch
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
    })])
    .card();
