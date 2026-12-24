// Generated from the card store by `just card header`: notes go below the end marker.
//! Crosswinds {1}{G}
//! Enchantment
//!
//! Creatures with flying get -2/-0.
// End of the generated card header.
// Provisional (unread 18c67dfcc7d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crosswinds
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(-2, 0)],
    })])
    .card();
