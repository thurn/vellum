// Generated from the card store by `just card header`: notes go below the end marker.
//! Rumble Arena
//! Land
//!
//! Vigilance
//! When this land enters, scry 1. (Look at the top card of your library. You may put it on the
//! bottom.)
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RumbleArena
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&scry(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
