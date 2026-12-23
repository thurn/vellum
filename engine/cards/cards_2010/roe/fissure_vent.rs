// Generated from the card store by `just card header`: notes go below the end marker.
//! Fissure Vent {3}{R}{R}
//! Sorcery
//!
//! Choose one or both —
//! • Destroy target artifact.
//! • Destroy target nonbasic land.
// End of the generated card header.
// Phase draft 43b233f04a88: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FissureVent
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                    ]),
                )],
            ),
        ],
    ))])
    .card();
