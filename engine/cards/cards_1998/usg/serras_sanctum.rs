// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra's Sanctum
//! Legendary Land
//!
//! {T}: Add {W} for each enchantment you control.
// End of the generated card header.
// Provisional (unread 01e64215ea93, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerrasSanctum
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::White,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]))),
        )],
    )])
    .card();
