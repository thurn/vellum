// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunter Sliver {1}{R}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have provoke. (Whenever a Sliver attacks, its controller may have target
//! creature defending player controls untap and block it if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HunterSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::PROVOKE])
    .card();
