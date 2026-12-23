// Generated from the card store by `just card header`: notes go below the end marker.
//! Rescue Skiff {5}{W}
//! Artifact — Spacecraft, 5/6
//!
//! When this Spacecraft enters, return target creature or enchantment card from your graveyard to
//! the battlefield.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 10+.)
//! 10+ | Flying
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RescueSkiff
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
                yours(),
            ])))
            .effect(&return_to_battlefield(target())),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<10>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(6)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card();
