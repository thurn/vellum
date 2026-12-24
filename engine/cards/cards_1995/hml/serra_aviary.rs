// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Aviary {3}{W}
//! World Enchantment
//!
//! Creatures with flying get +1/+1.
// End of the generated card header.
// Provisional (unread 2a325ebee6cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerraAviary
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
