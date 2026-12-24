// Generated from the card store by `just card header`: notes go below the end marker.
//! Simplify {G}
//! Sorcery
//!
//! Each player sacrifices an enchantment of their choice.
// End of the generated card header.
// Provisional (unread eeec8b2ed3ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Simplify
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(
        each_player(),
        Filter::Types(Types::ENCHANTMENT),
        1,
    ))])
    .card();
