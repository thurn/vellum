// Generated from the card store by `just card header`: notes go below the end marker.
//! Synchronous Sliver {4}{U}
//! Creature — Sliver, 3/3
//!
//! All Sliver creatures have vigilance.
// End of the generated card header.
// Provisional (unread 0832a3646b39, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SynchronousSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
