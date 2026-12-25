// Generated from the card store by `just card header`: notes go below the end marker.
//! Talisman of Dominance {2}
//! Artifact
//!
//! {T}: Add {C}.
//! {T}: Add {U} or {B}. This artifact deals 1 damage to you.
// End of the generated card header.
// Provisional (unread c729c74af7e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalismanOfDominance
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b00_0110,
                        amount: 1,
                    },
                ),
                deal_damage_to(you(), 1),
            ]),
        ),
    ])
    .card();
