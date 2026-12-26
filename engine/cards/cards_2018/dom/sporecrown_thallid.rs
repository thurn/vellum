// Generated from the card store by `just card header`: notes go below the end marker.
//! Sporecrown Thallid {1}{G}
//! Creature — Fungus, 2/2
//!
//! Each other creature you control that's a Fungus or Saproling gets +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other creature you control that's a Fungus or Saproling."
const FUNGI_AND_SAPROLINGS: Objects = permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Fungus),
        Filter::Subtype(Subtype::Saproling),
    ]),
]));

pub static CARD: CardDef = Printed::SporecrownThallid
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&FUNGI_AND_SAPROLINGS),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
