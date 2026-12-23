// Generated from the card store by `just card header`: notes go below the end marker.
//! Pinnacle Kill-Ship {7}
//! Artifact — Spacecraft, 7/7
//!
//! When this Spacecraft enters, it deals 10 damage to up to one target creature.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
//! 7+ | Flying
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PinnacleKillShip
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(10),
            }),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<7>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(7), &Amount::Fixed(7)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card();
