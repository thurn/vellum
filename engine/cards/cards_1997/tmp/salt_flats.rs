// Generated from the card store by `just card header`: notes go below the end marker.
//! Salt Flats
//! Land
//!
//! This land enters tapped.
//! {T}: Add {C}.
//! {T}: Add {W} or {B}. This land deals 1 damage to you.
// End of the generated card header.
// Provisional (unread d56678c7ed0a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaltFlats
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b00_0101,
                        amount: 1,
                    },
                ),
                deal_damage_to(you(), 1),
            ]),
        ),
    ])
    .card();
