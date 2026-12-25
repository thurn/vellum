// Generated from the card store by `just card header`: notes go below the end marker.
//! The Balrog, Flame of Udûn {3}{B}{R}
//! Legendary Creature — Avatar Demon, 7/7
//!
//! Trample
//! When a legendary creature an opponent controls dies, put The Balrog on the bottom of its owner's
//! library.
// End of the generated card header.
// Provisional (unread 57e3e411b8fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ])),
);

pub static CARD: CardDef = Printed::TheBalrogFlameOfUdun
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&put_into_library(this(), LibraryPosition::Bottom))
    ])
    .card();
