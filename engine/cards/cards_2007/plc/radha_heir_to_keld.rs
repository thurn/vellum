// Generated from the card store by `just card header`: notes go below the end marker.
//! Radha, Heir to Keld {R}{G}
//! Legendary Creature — Elf Warrior, 2/2
//!
//! Whenever Radha attacks, you may add {R}{R}.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread 8dd842eee850, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadhaHeirToKeld
    .abilities(&[
        whenever_attacks(&may(
            you(),
            &add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(2)),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();
