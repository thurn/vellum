// Generated from the card store by `just card header`: notes go below the end marker.
//! Major Teroh {3}{W}
//! Legendary Creature — Bird Soldier, 2/3
//!
//! Flying
//! {3}{W}{W}, Sacrifice Major Teroh: Exile all black creatures.
// End of the generated card header.
// Provisional (unread 13cf0b9c508a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MajorTeroh
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{W}{W}"), &[CostPart::SACRIFICE])).effect(&exile(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ])),
        )),
    ])
    .card();
