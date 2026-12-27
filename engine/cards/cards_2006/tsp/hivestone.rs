// Generated from the card store by `just card header`: notes go below the end marker.
//! Hivestone {2}
//! Artifact
//!
//! Creatures you control are Slivers in addition to their other creature types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hivestone
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddSubtype(Subtype::Sliver)],
    })])
    .card();
