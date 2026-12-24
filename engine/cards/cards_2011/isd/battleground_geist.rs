// Generated from the card store by `just card header`: notes go below the end marker.
//! Battleground Geist {4}{U}
//! Creature — Spirit, 3/3
//!
//! Flying
//! Other Spirit creatures you control get +1/+0.
// End of the generated card header.
// Provisional (unread d66153c79aea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlegroundGeist
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Spirit),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
