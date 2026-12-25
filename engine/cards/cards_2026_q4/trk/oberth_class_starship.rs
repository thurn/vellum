// Generated from the card store by `just card header`: notes go below the end marker.
//! Oberth-Class Starship {1}{W}
//! Artifact — Spacecraft, 2/2
//!
//! When this Spacecraft enters, search your library for a basic Plains card, reveal it, put it into
//! your hand, then shuffle.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
//! 6+ | Flying
// End of the generated card header.
// Provisional (unread 970fae59a67d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OberthClassStarship
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        )),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<6>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card();
