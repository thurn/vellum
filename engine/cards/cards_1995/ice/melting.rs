// Generated from the card store by `just card header`: notes go below the end marker.
//! Melting {3}{R}
//! Enchantment
//!
//! All lands are no longer snow.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Melting
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(land()),
        condition: None,
        modifications: &[Modification::RemoveSupertypes(Supertypes::SNOW)],
    })])
    .card();
