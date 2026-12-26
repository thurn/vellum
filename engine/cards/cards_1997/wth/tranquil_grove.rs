// Generated from the card store by `just card header`: notes go below the end marker.
//! Tranquil Grove {1}{G}
//! Enchantment
//!
//! {1}{G}{G}: Destroy all other enchantments.
// End of the generated card header.
// Provisional (unread a4cdd3eb9812, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranquilGrove
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}{G}"))).effect(&destroy(Objects::Other(
            &permanents(Filter::Types(Types::ENCHANTMENT)),
        ))),
    ])
    .card();
