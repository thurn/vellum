// Generated from the card store by `just card header`: notes go below the end marker.
//! Suurok-Class Science Vessel {2}{U}
//! Artifact — Spacecraft, 3/2
//!
//! When this Spacecraft enters, draw a card.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 5+.)
//! 5+ | Flying
// End of the generated card header.
// Provisional (unread d2cf4eb05516, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuurokClassScienceVessel
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<5>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(2)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card();
