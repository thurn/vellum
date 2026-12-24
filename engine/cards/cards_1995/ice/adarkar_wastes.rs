// Generated from the card store by `just card header`: notes go below the end marker.
//! Adarkar Wastes
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {W} or {U}. This land deals 1 damage to you.
// End of the generated card header.
// Provisional (unread 5350fc5f1d5b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdarkarWastes
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b00_0011,
                        amount: 1,
                    },
                ),
                deal_damage_to(you(), 1),
            ]),
        ),
    ])
    .card();
