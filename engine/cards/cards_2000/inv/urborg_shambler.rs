// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Shambler {2}{B}{B}
//! Creature — Horror, 4/3
//!
//! Other black creatures get -1/-1.
// End of the generated card header.
// Provisional (unread cb2b783e7710, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgShambler
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::BLACK),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(-1, -1)],
    })])
    .card();
