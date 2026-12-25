// Generated from the card store by `just card header`: notes go below the end marker.
//! Rune of Protection: White {1}{W}
//! Enchantment
//!
//! {W}: The next time a white source of your choice would deal damage to you this turn, prevent
//! that damage.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 7ed0372fcf92, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuneOfProtectionWhite
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&prevent_damage(
            Recipients::Players(you()),
            Prevention::NextTime,
            Some(&Filter::Colors(Colors::WHITE)),
            PreventSide::To,
            false,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
