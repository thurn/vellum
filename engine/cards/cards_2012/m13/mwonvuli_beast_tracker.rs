// Generated from the card store by `just card header`: notes go below the end marker.
//! Mwonvuli Beast Tracker {1}{G}{G}
//! Creature — Human Scout, 2/1
//!
//! When this creature enters, search your library for a creature card with deathtouch, hexproof,
//! reach, or trample and reveal it. Shuffle and put that card on top.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MwonvuliBeastTracker
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AnyOf(&[
                Filter::Keywords(Keywords::DEATHTOUCH),
                Filter::Keywords(Keywords::HEXPROOF),
                Filter::Keywords(Keywords::REACH),
                Filter::Keywords(Keywords::TRAMPLE),
            ]),
        ]),
        Found::RevealOnTopAfterShuffle,
    ))])
    .card();
