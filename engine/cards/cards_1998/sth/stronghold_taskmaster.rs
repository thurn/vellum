// Generated from the card store by `just card header`: notes go below the end marker.
//! Stronghold Taskmaster {2}{B}{B}
//! Creature — Giant Minion, 4/3
//!
//! Other black creatures get -1/-1.
// End of the generated card header.
// Provisional (unread 85c609a782b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrongholdTaskmaster
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::BLACK),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(-1, -1)],
    })])
    .card();
