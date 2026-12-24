// Generated from the card store by `just card header`: notes go below the end marker.
//! Merciless Eviction {4}{W}{B}
//! Sorcery
//!
//! Choose one —
//! • Exile all artifacts.
//! • Exile all creatures.
//! • Exile all enchantments.
//! • Exile all planeswalkers.
// End of the generated card header.
// Provisional (unread 7a2b8f9089b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercilessEviction
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&exile(permanents(Filter::Types(Types::ARTIFACT))), &[]),
        Mode::new(&exile(permanents(Filter::Types(Types::CREATURE))), &[]),
        Mode::new(&exile(permanents(Filter::Types(Types::ENCHANTMENT))), &[]),
        Mode::new(&exile(permanents(Filter::Types(Types::PLANESWALKER))), &[]),
    ]))])
    .card();
