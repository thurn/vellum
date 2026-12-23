// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumen-Class Frigate {1}{W}
//! Artifact — Spacecraft, 3/5
//!
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 12+.)
//! 2+ | Other creatures you control get +1/+1.
//! 12+ | Flying, lifelink
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LumenClassFrigate
    .abilities(&[
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<2>(&[Modification::grant(0)])),
        Ability::static_ability(&LayerSpec::stationed::<12>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::LIFELINK)),
        ])),
    ])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(creature_you_control())),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
