// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt of the Eternals
//! Land
//!
//! When this land enters, you gain 1 life.
//! {T}: Add {C}.
//! {1}, {T}: Add {U}, {B}, or {R}.
// End of the generated card header.
// Provisional (unread 24a0b262a2fd, rulings, ui): `just set debt` says what is left to settle.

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
