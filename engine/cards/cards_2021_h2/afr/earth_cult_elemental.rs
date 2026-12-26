// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth-Cult Elemental {4}{R}{R}
//! Creature — Elemental, 6/6
//!
//! Siege Monster — When this creature enters, roll a d20.
//! 1—9 | Each player sacrifices a permanent of their choice.
//! 10—19 | Each opponent sacrifices a permanent of their choice.
//! 20 | Each opponent sacrifices two permanents of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthCultElemental
    .flavor_words(&[FlavorWord::new(0, "Siege Monster")])
    .abilities(&[when_enters(&Effect::roll_d(
        20,
        &[
            row(1, 9, &[sacrifice_chosen(each_player(), Filter::Any, 1)]),
            row(10, 19, &[sacrifice_chosen(each_opponent(), Filter::Any, 1)]),
            row(20, 20, &[sacrifice_chosen(each_opponent(), Filter::Any, 2)]),
        ],
    ))])
    .card();
