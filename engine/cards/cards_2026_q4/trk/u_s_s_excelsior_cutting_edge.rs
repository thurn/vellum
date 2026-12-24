// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Excelsior, Cutting Edge {3}{W}
//! Legendary Artifact — Spacecraft, 4/4
//!
//! When U.S.S. Excelsior enters, destroy target tapped creature an opponent controls.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
//! 8+ | Flying
// End of the generated card header.
// Provisional (unread 1c2ad975256b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::USSExcelsiorCuttingEdge
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Tapped,
                ]),
            ))
            .effect(&destroy(target())),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card();
