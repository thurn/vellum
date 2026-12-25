// Generated from the card store by `just card header`: notes go below the end marker.
//! Wirewood Channeler {3}{G}
//! Creature — Elf Druid, 2/2
//!
//! {T}: Add X mana of any one color, where X is the number of Elves on the battlefield.
// End of the generated card header.
// Provisional (unread 34a307bf5ab0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WirewoodChanneler
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted_of_one_color(Amount::Count(&permanents(
            Filter::Subtype(Subtype::Elf),
        )))],
    )
    .where_x()])
    .card();
