// Generated from the card store by `just card header`: notes go below the end marker.
//! Attrition {1}{B}{B}
//! Enchantment
//!
//! {B}, Sacrifice a creature: Destroy target nonblack creature.
// End of the generated card header.
// Provisional (unread 8c9f5f55fbe3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Attrition
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ]),
    ))
    .effect(&destroy(target()))])
    .card();
