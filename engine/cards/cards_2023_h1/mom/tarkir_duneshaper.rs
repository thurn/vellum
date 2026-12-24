// Generated from the card store by `just card header`: notes go below the end marker.
//! Tarkir Duneshaper {W}
//! Creature — Dog Warrior, 1/2
//!
//! {4}{G/P}: Transform this creature. Activate only as a sorcery. ({G/P} can be paid with either
//! {G} or 2 life.)
//!
//! Burnished Dunestomper
//! Creature — Phyrexian Dog Warrior, 4/3
//!
//! Trample
// End of the generated card header.
// Provisional (unread 354ab302a46e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TarkirDuneshaper,
    PrintedShape::TarkirDuneshaper,
    &[
        Printed::TarkirDuneshaper.abilities(&[Ability::activated(Cost::mana(mana("{G/P}{4}")))
            .as_a_sorcery()
            .effect(&transform(this()))]),
        Printed::BurnishedDunestomper.keywords(Keywords::TRAMPLE),
    ],
);
