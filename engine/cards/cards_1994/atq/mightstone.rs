// Generated from the card store by `just card header`: notes go below the end marker.
//! Mightstone {4}
//! Artifact
//!
//! Attacking creatures get +1/+0.
// End of the generated card header.
// Provisional (unread 329a4154fbfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mightstone
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
