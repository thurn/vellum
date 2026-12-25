// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of Protection: Green {1}{W}
//! Enchantment
//!
//! {1}: The next time a green source of your choice would deal damage to you this turn, prevent
//! that damage.
// End of the generated card header.
// Provisional (unread 8156e691dcfb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CircleOfProtectionGreen
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&prevent_damage(
            Recipients::Players(you()),
            Prevention::NextTime,
            Some(&Filter::Colors(Colors::GREEN)),
            PreventSide::To,
            false,
        )),
    ])
    .card();
