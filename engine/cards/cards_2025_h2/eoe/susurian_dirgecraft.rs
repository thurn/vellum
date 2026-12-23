// Generated from the card store by `just card header`: notes go below the end marker.
//! Susurian Dirgecraft {4}{B}
//! Artifact — Spacecraft, 4/3
//!
//! When this Spacecraft enters, each opponent sacrifices a nontoken creature of their choice.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
//! 7+ | Flying
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SusurianDirgecraft
    .abilities(&[
        when_enters(&sacrifice_chosen(
            each_opponent(),
            Filter::All(&[creature(), nontoken()]),
            1,
        )),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<7>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card();
