// Generated from the card store by `just card header`: notes go below the end marker.
//! Wurmwall Sweeper {2}
//! Artifact — Spacecraft, 2/2
//!
//! When this Spacecraft enters, surveil 2.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 4+.)
//! 4+ | Flying
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WurmwallSweeper
    .abilities(&[
        when_enters(&surveil(you(), 2)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<4>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card();
