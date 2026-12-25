// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Reef
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {U} or {R}. This land deals 1 damage to you.
// End of the generated card header.
// Provisional (unread 54b6a428af0a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanReef
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b00_1010,
                        amount: 1,
                    },
                ),
                deal_damage_to(you(), 1),
            ]),
        ),
    ])
    .card();
