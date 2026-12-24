// Generated from the card store by `just card header`: notes go below the end marker.
//! Tel-Jilad Lifebreather {4}{G}
//! Creature — Troll Shaman, 3/2
//!
//! {G}, {T}, Sacrifice a Forest: Regenerate target creature.
// End of the generated card header.
// Provisional (unread ef31812437a7, rulings, ui): `just set debt` says what is left to settle.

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
