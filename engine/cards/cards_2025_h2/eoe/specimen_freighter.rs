// Generated from the card store by `just card header`: notes go below the end marker.
//! Specimen Freighter {5}{U}
//! Artifact — Spacecraft, 4/7
//!
//! When this Spacecraft enters, return up to two target non-Spacecraft creatures to their owners'
//! hands.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 9+.)
//! 9+ | Flying
//! Whenever this Spacecraft attacks, defending player mills four cards.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpecimenFreighter
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Spacecraft)),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<9>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(7)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::grant(0),
        ])),
    ])
    .grants(&[whenever_attacks(&mill(defending_player(), 4))])
    .card();
