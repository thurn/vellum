// Generated from the card store by `just card header`: notes go below the end marker.
//! Terra Eternal {2}{W}
//! Enchantment
//!
//! All lands have indestructible.
// End of the generated card header.
// Provisional (unread a19ae4ac124d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerraEternal
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::LAND)),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])
    .card();
