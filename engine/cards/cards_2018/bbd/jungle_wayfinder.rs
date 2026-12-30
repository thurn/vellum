// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Wayfinder {2}{G}
//! Creature — Elf Warrior, 3/3
//!
//! When this creature enters, each player may search their library for a basic land card, reveal
//! it, put it into their hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::BASIC),
]);

pub static CARD: CardDef = Printed::JungleWayfinder
    .abilities(&[when_enters(&for_each_player(
        each_player(),
        &may(
            that_player(),
            &search(that_player(), BASIC_LAND, Found::RevealToHand),
        ),
    ))])
    .card();
