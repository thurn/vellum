// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Surge {1}{R}
//! Enchantment
//!
//! Creatures you control get +1/-1.
// End of the generated card header.
// Provisional (unread f0a11d8ce9af, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneSurge
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, -1)],
    })])
    .card();
