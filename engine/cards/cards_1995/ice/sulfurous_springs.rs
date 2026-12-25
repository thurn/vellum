// Generated from the card store by `just card header`: notes go below the end marker.
//! Sulfurous Springs
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {B} or {R}. This land deals 1 damage to you.
// End of the generated card header.
// Provisional (unread 6fc10c4a8446, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SulfurousSprings
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b00_1100,
                        amount: 1,
                    },
                ),
                deal_damage_to(you(), 1),
            ]),
        ),
    ])
    .card();
