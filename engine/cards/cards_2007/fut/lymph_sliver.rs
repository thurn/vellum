// Generated from the card store by `just card header`: notes go below the end marker.
//! Lymph Sliver {4}{W}
//! Creature — Sliver, 3/3
//!
//! All Sliver creatures have absorb 1. (If a source would deal damage to a Sliver, prevent 1 of
//! that damage.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LymphSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::absorb(1)])
    .card();
