// Generated from the card store by `just card header`: notes go below the end marker.
//! Niv-Mizzet Reborn {W}{U}{B}{R}{G}
//! Legendary Creature — Dragon Avatar, 6/6
//!
//! Flying
//! When Niv-Mizzet enters, reveal the top ten cards of your library. For each color pair, choose a
//! card that's exactly those colors from among them. Put the chosen cards into your hand and the
//! rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NivMizzetReborn
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&dig(
        you(),
        10,
        Taken::OneOfEachColorPair,
        LibraryOrder::Random,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NIV: &str = Card::NivMizzetReborn;
    /// White and black.
    const DESPARK: &str = Card::Despark;
    /// White and black too.
    const MORTIFY: &str = Card::Mortify;
    /// Black and red.
    const DREADBORE: &str = Card::Dreadbore;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "one card of each color pair goes to the hand, and one color or three is no pair",
    )
    .interaction(&[DESPARK, MORTIFY, DREADBORE])
    .battlefield(
        P0,
        &[
            Card::Plains,
            Card::Island,
            Card::Swamp,
            Card::Mountain,
            Card::Forest,
        ],
    )
    .hand(P0, &[NIV])
    .library(P0, &[DESPARK, MORTIFY, DREADBORE, NIV, Prop::GreenCreature])
    .actions(&[
        ME.casts(NIV),
        Resolve,
        Resolve,
        ME.picks(MORTIFY),
        ME.has(Zone::Hand, MORTIFY, 1),
        ME.has(Zone::Hand, DREADBORE, 1),
        ME.has(Zone::Hand, DESPARK, 0),
        ME.has(Zone::Hand, NIV, 0),
        ME.has(Zone::Hand, Prop::GreenCreature, 0),
    ])];
}
