// Generated from the card store by `just card header`: notes go below the end marker.
//! Jacques le Vert {1}{R}{G}{W}
//! Legendary Creature — Human Warrior, 3/2
//!
//! Green creatures you control get +0/+2.
// End of the generated card header.
// Provisional (unread 4e5d7f2ec46d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JacquesLeVert
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 2)],
    })])
    .card();
