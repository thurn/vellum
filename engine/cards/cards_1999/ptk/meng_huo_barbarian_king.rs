// Generated from the card store by `just card header`: notes go below the end marker.
//! Meng Huo, Barbarian King {3}{G}{G}
//! Legendary Creature — Human Barbarian Soldier, 4/4
//!
//! Other green creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread 7e36ed229ad8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MengHuoBarbarianKing
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
