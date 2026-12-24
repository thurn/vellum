// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Orator {3}{W}
//! Creature — Human Cleric, 1/4
//!
//! Other creatures you control get +0/+1.
// End of the generated card header.
// Provisional (unread 18617af087b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessedOrator
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .card();
