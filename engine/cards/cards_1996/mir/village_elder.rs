// Generated from the card store by `just card header`: notes go below the end marker.
//! Village Elder {G}
//! Creature — Human Druid, 1/1
//!
//! {G}, {T}, Sacrifice a Forest: Regenerate target creature.
// End of the generated card header.
// Phase draft f5c2121d8448: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VillageElder
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Forest)),
        ],
    ))
    .target(&TargetSpec::creature())
    .effect(&regenerate(target()))])
    .card();
