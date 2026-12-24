// Generated from the card store by `just card header`: notes go below the end marker.
//! Assault Drone {3}{B}
//! Artifact Creature — Borg, 2/4
//!
//! Artifact creatures you control get +1/+0.
// End of the generated card header.
// Provisional (unread ce92bd8ddb78, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssaultDrone
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
