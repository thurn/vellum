// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismatic Omen {1}{G}
//! Enchantment
//!
//! Lands you control are every basic land type in addition to their other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismaticOmen
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[land(), yours()])),
        condition: None,
        modifications: &[Modification::AddEveryBasicLandType],
    })])
    .card();
