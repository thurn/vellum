// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Defiant, Tough Little Ship {6}
//! Legendary Artifact — Spacecraft, 7/4
//!
//! When U.S.S. Defiant enters, destroy up to one target artifact or enchantment.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 5+.)
//! 5+ | Flying, hexproof
// End of the generated card header.
// Provisional (unread eec222cab7a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::USSDefiantToughLittleShip
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<5>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(7), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::HEXPROOF)),
        ])),
    ])
    .card();
