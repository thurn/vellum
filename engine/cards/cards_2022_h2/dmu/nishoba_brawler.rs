// Generated from the card store by `just card header`: notes go below the end marker.
//! Nishoba Brawler {1}{G}
//! Creature — Cat Warrior, */3
//!
//! Trample
//! Domain — Nishoba Brawler's power is equal to the number of basic land types among lands you
//! control.
// End of the generated card header.
// Provisional (unread aef6300f5fae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NishobaBrawler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Distinct(
            Quality::BasicLandType,
            &permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
        ))],
    })
    .domain()])
    .card();
