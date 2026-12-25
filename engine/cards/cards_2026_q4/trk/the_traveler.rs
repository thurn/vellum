// Generated from the card store by `just card header`: notes go below the end marker.
//! The Traveler {G}{U}
//! Legendary Creature — Scout, */3
//!
//! Reach, vigilance
//! Strange new worlds — The Traveler's power is equal to the number of differently named lands you
//! control.
// End of the generated card header.
// Provisional (unread b28466fef71c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheTraveler
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Distinct(
            Quality::Name,
            &permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
        ))],
    })])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();
