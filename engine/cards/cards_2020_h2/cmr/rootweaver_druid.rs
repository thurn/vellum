// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootweaver Druid {2}{G}
//! Creature — Elf Druid, 2/1
//!
//! When this creature enters, each opponent may search their library for up to three basic land
//! cards. They each put one of those cards onto the battlefield tapped under your control and the
//! rest onto the battlefield tapped under their control. Then each player who searched their
//! library this way shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::RootweaverDruid
    .abilities(&[when_enters(&for_each_player(
        Players::EachOpponent,
        &may(
            that_player(),
            &Effect::Search {
                player: Players::ThatPlayer,
                filter: BASIC_LAND,
                count: Amount::Fixed(3),
                found: Found::OntoBattlefieldTappedOneUnderYou,
            },
        ),
    ))])
    .card();
