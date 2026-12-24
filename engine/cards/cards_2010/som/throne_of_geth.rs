// Generated from the card store by `just card header`: notes go below the end marker.
//! Throne of Geth {2}
//! Artifact
//!
//! {T}, Sacrifice an artifact: Proliferate. (Choose any number of permanents and/or players, then
//! give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 5fe2140b7165, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThroneOfGeth
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
    ]))
    .effect(&Effect::Proliferate)])
    .card();
