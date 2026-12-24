// Generated from the card store by `just card header`: notes go below the end marker.
//! Triangle of War {1}
//! Artifact
//!
//! {2}, Sacrifice this artifact: Target creature you control fights target creature an opponent
//! controls. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (unread 3ab50f43aa0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriangleOfWar
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ),
            ])
            .effect(&fight(target(), nth_target(1))),
    ])
    .card();
