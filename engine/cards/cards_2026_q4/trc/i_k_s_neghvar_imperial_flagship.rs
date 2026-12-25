// Generated from the card store by `just card header`: notes go below the end marker.
//! I.K.S. Negh'Var, Imperial Flagship {3}
//! Legendary Artifact — Spacecraft, 6/6
//!
//! Klingons and Warriors you control have vigilance.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 10+.)
//! 10+ | Flying, vigilance
// End of the generated card header.
// Provisional (unread 3df56c4f731b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IKSNeghvarImperialFlagship
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Klingon),
                    Filter::Subtype(Subtype::Warrior),
                ]),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<10>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
        ])),
    ])
    .card();
