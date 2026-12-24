// Generated from the card store by `just card header`: notes go below the end marker.
//! Harried Artisan {2}{R}
//! Creature — Human Artificer, 2/3
//!
//! Haste
//! {3}{W/P}: Transform this creature. Activate only as a sorcery. ({W/P} can be paid with either
//! {W} or 2 life.)
//!
//! Phyrexian Skyflayer
//! Creature — Phyrexian Artificer, 3/4
//!
//! Flying, haste
// End of the generated card header.
// Phase draft 9083f9216e38: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HarriedArtisan,
    PrintedShape::HarriedArtisan,
    &[
        Printed::HarriedArtisan
            .keywords(Keywords::HASTE)
            .abilities(&[Ability::activated(Cost::mana(mana("{W/P}{3}")))
                .as_a_sorcery()
                .effect(&transform(this()))]),
        Printed::PhyrexianSkyflayer.keywords(Keywords::FLYING.union(Keywords::HASTE)),
    ],
);
