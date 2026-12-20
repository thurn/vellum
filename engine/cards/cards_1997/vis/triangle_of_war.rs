// Generated from the card store by `just card header`: notes go below the end marker.
//! Triangle of War {1}
//! Artifact
//!
//! {2}, Sacrifice this artifact: Target creature you control fights target creature an opponent
//! controls. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Phase draft 3ab50f43aa0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
