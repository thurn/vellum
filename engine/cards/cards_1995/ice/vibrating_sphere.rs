// Generated from the card store by `just card header`: notes go below the end marker.
//! Vibrating Sphere {4}
//! Artifact
//!
//! During your turn, creatures you control get +2/+0.
//! During turns other than yours, creatures you control get -0/-2.
// End of the generated card header.
// Provisional (unread 7a7793e1c6b7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VibratingSphere
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::Not(&Condition::TurnOf(Players::You))),
            modifications: &[Modification::ModifyPt(0, -2)],
        }),
    ])
    .card();
