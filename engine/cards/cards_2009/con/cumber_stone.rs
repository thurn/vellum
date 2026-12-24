// Generated from the card store by `just card header`: notes go below the end marker.
//! Cumber Stone {3}{U}
//! Artifact
//!
//! Creatures your opponents control get -1/-0.
// End of the generated card header.
// Provisional (unread 0b0174ebb1c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CumberStone
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(-1, 0)],
    })])
    .card();
