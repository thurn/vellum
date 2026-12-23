// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt of the Eternals
//! Land
//!
//! When this land enters, you gain 1 life.
//! {T}: Add {C}.
//! {1}, {T}: Add {U}, {B}, or {R}.
// End of the generated card header.
// Phase draft 24a0b262a2fd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryptOfTheEternals
    .abilities(&[
        when_enters(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet {
                colors: 0b00_1110,
                amount: 1,
            },
        ),
    ])
    .card();
