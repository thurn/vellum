// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaysa {3}{G}{G}
//! Legendary Creature — Elf Druid, 2/3
//!
//! Green creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread 6c1acfbd1266, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Kaysa
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
