// Generated from the card store by `just card header`: notes go below the end marker.
//! Hanna's Custody {2}{W}
//! Enchantment
//!
//! All artifacts have shroud. (They can't be the targets of spells or abilities.)
// End of the generated card header.
// Provisional (unread e6ecfc46a8e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HannasCustody
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::ARTIFACT)),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
    })])
    .card();
