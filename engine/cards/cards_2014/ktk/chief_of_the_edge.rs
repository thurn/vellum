// Generated from the card store by `just card header`: notes go below the end marker.
//! Chief of the Edge {W}{B}
//! Creature — Human Warrior, 3/2
//!
//! Other Warrior creatures you control get +1/+0.
// End of the generated card header.
// Provisional (unread 6db71a4f2c90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChiefOfTheEdge
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Warrior),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
