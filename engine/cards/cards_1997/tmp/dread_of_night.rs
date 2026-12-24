// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread of Night {B}
//! Enchantment
//!
//! White creatures get -1/-1.
// End of the generated card header.
// Provisional (unread d1934e0f8bd9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadOfNight
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::WHITE),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(-1, -1)],
    })])
    .card();
