// Generated from the card store by `just card header`: notes go below the end marker.
//! Uthros Scanship {3}{U}
//! Artifact — Spacecraft, 4/4
//!
//! When this Spacecraft enters, draw two cards, then discard a card.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
//! 8+ | Flying
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UthrosScanship
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 2), discard(you(), 1)])),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card();
