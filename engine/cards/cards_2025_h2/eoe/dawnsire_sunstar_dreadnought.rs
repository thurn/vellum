// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnsire, Sunstar Dreadnought {5}
//! Legendary Artifact — Spacecraft, 20/20
//!
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 20+.)
//! 10+ | Whenever you attack, Dawnsire deals 100 damage to up to one target creature or
//! planeswalker.
//! 20+ | Flying
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnsireSunstarDreadnought
    .abilities(&[
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<10>(&[Modification::grant(0)])),
        Ability::static_ability(&LayerSpec::stationed::<20>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(20), &Amount::Fixed(20)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .grants(&[Ability::triggered(&Trigger::attack(Players::You))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(100),
        })])
    .card();
