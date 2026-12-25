// Generated from the card store by `just card header`: notes go below the end marker.
//! Scion of Oona {2}{U}
//! Creature — Faerie Soldier, 1/1
//!
//! Flash
//! Flying
//! Other Faerie creatures you control get +1/+1.
//! Other Faeries you control have shroud. (They can't be the targets of spells or abilities.)
// End of the generated card header.
// Provisional (unread 31301bb14057, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScionOfOona
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Faerie),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Faerie),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
    ])
    .card();
