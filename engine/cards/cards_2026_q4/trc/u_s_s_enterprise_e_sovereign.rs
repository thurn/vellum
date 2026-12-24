// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Enterprise-E, Sovereign {3}{W}{W}
//! Legendary Artifact — Spacecraft, 7/7
//!
//! When U.S.S. Enterprise-E enters, destroy all tapped creatures.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
//! 8+ | Flying, vigilance
// End of the generated card header.
// Provisional (unread 055085684a6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::USSEnterpriseESovereign
    .abilities(&[
        when_enters(&destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Tapped,
        ])))),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(7), &Amount::Fixed(7)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
        ])),
    ])
    .card();
