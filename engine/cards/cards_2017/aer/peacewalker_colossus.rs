// Generated from the card store by `just card header`: notes go below the end marker.
//! Peacewalker Colossus {3}
//! Artifact — Vehicle, 6/6
//!
//! {1}{W}: Another target Vehicle you control becomes an artifact creature until end of turn.
//! Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread eae7d780d6cb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeacewalkerColossus
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(
                &TargetSpec::one(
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
        Ability::crew(4),
    ])
    .card();
