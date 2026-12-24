// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Nation's Conquest {2}{R}
//! Enchantment
//!
//! Creatures you control get +1/+0.
// End of the generated card header.
// Provisional (unread 7fe2e261cdff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireNationsConquest
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
