// Generated from the card store by `just card header`: notes go below the end marker.
//! Botanical Sanctum
//! Land
//!
//! This land enters tapped unless you control two or fewer other lands.
//! {T}: Add {G} or {U}.
// End of the generated card header.
// Provisional (unread fde9f12ed156, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BotanicalSanctum
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_few_lands(2)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
    ])
    .card();
