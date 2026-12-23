// Generated from the card store by `just card header`: notes go below the end marker.
//! Tel-Jilad Lifebreather {4}{G}
//! Creature — Troll Shaman, 3/2
//!
//! {G}, {T}, Sacrifice a Forest: Regenerate target creature.
// End of the generated card header.
// Phase draft ef31812437a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelJiladLifebreather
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
