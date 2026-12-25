// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum Weaver {1}{G}
//! Enchantment Creature — Dryad, 0/2
//!
//! {T}: Add X mana of any one color, where X is the number of enchantments you control.
// End of the generated card header.
// Provisional (unread d5b5032db162, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctumWeaver
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted_of_one_color(Amount::Count(&permanents(
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]),
        )))],
    )
    .where_x()])
    .card();
