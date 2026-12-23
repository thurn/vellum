// Generated from the card store by `just card header`: notes go below the end marker.
//! Need for Speed {R}
//! Enchantment
//!
//! Sacrifice a land: Target creature gains haste until end of turn.
// End of the generated card header.
// Phase draft ae6b24f1cda4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeedForSpeed
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
