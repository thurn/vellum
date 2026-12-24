// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Harvest {1}{R}
//! Enchantment
//!
//! {1}{R}, Sacrifice a creature: Destroy target nonbasic land.
// End of the generated card header.
// Provisional (unread 09bd9c4d8cd0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanHarvest
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
        ]),
    ))
    .effect(&destroy(target()))])
    .card();
