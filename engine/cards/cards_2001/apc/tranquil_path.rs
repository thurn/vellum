// Generated from the card store by `just card header`: notes go below the end marker.
//! Tranquil Path {4}{G}
//! Sorcery
//!
//! Destroy all enchantments.
//! Draw a card.
// End of the generated card header.
// Provisional (unread e082971c0c16, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranquilPath
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::ENCHANTMENT))),
        draw(you(), 1),
    ]))])
    .card();
