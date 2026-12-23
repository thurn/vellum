// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirsdag Flayer {1}{B}
//! Creature — Human Cleric, 1/1
//!
//! {3}{B}, {T}, Sacrifice a Human: Destroy target creature.
// End of the generated card header.
// Phase draft d4fd58885ffe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkirsdagFlayer
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Human)),
        ],
    ))
    .target(&TargetSpec::creature())
    .effect(&destroy(target()))])
    .card();
