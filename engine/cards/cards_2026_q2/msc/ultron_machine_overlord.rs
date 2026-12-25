// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultron, Machine Overlord {5}
//! Legendary Artifact Creature — Robot Villain, 4/4
//!
//! Flying
//! Other Robots and Constructs you control get +2/+2.
// End of the generated card header.
// Provisional (unread 959200af7dbe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UltronMachineOverlord
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Robot),
                Filter::Subtype(Subtype::Construct),
            ]),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
