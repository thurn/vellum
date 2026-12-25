// Generated from the card store by `just card header`: notes go below the end marker.
//! Strixhaven Skycoach {3}
//! Artifact — Vehicle, 3/2
//!
//! Flying
//! When this Vehicle enters, you may search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 27196bb157cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrixhavenSkycoach
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
        )),
        Ability::crew(2),
    ])
    .card();
