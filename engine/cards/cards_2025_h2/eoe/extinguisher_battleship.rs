// Generated from the card store by `just card header`: notes go below the end marker.
//! Extinguisher Battleship {8}
//! Artifact — Spacecraft, 10/10
//!
//! When this Spacecraft enters, destroy target noncreature permanent. Then this Spacecraft deals 4
//! damage to each creature.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 5+.)
//! 5+ | Flying, trample
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtinguisherBattleship
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&sequence(&[
                destroy(target()),
                Effect::DealDamage {
                    to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                    amount: Amount::Fixed(4),
                },
            ])),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<5>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(10), &Amount::Fixed(10)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::TRAMPLE)),
        ])),
    ])
    .card();
