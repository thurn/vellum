// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlefield Forge
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {R} or {W}. This land deals 1 damage to you.
// End of the generated card header.
// Provisional (unread cfd2d59d146e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlefieldForge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b00_1001,
                        amount: 1,
                    },
                ),
                deal_damage_to(you(), 1),
            ]),
        ),
    ])
    .card();
