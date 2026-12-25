// Generated from the card store by `just card header`: notes go below the end marker.
//! Rune of Protection: Lands {1}{W}
//! Enchantment
//!
//! {W}: The next time a land source of your choice would deal damage to you this turn, prevent that
//! damage.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 9b1fb2afcf0a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuneOfProtectionLands
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&prevent_damage(
            Recipients::Players(you()),
            Prevention::NextTime,
            Some(&Filter::Types(Types::LAND)),
            PreventSide::To,
            false,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
