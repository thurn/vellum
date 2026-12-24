// Generated from the card store by `just card header`: notes go below the end marker.
//! Karplusan Forest
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {R} or {G}. This land deals 1 damage to you.
// End of the generated card header.
// Provisional (unread aaafe2d5a08b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarplusanForest
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b01_1000,
                        amount: 1,
                    },
                ),
                deal_damage_to(you(), 1),
            ]),
        ),
    ])
    .card();
