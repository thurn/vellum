// Generated from the card store by `just card header`: notes go below the end marker.
//! Mobilizer Mech {1}{U}
//! Artifact — Vehicle, 3/4
//!
//! Flying
//! Whenever this Vehicle becomes crewed, up to one other target Vehicle you control becomes an
//! artifact creature until end of turn.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 764b73924ba3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MobilizerMech
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_CREWED)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Vehicle),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddTypes(
                    Types::ARTIFACT.union(Types::CREATURE),
                )],
                Duration::EndOfTurn,
            )),
        Ability::crew(3),
    ])
    .card();
