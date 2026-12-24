// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonded Herdbeast {4}{G}
//! Creature — Beast, 4/5
//!
//! {4}{R/P}: Transform this creature. Activate only as a sorcery. ({R/P} can be paid with either
//! {R} or 2 life.)
//!
//! Plated Kilnbeast
//! Creature — Phyrexian Beast, 7/5
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
// End of the generated card header.
// Phase draft 0c80e2c71a01: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BondedHerdbeast,
    PrintedShape::BondedHerdbeast,
    &[
        Printed::BondedHerdbeast.abilities(&[Ability::activated(Cost::mana(mana("{R/P}{4}")))
            .as_a_sorcery()
            .effect(&transform(this()))]),
        Printed::PlatedKilnbeast.keywords(Keywords::MENACE),
    ],
);
