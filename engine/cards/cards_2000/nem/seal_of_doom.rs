// Generated from the card store by `just card header`: notes go below the end marker.
//! Seal of Doom {2}{B}
//! Enchantment
//!
//! Sacrifice this enchantment: Destroy target nonblack creature. It can't be regenerated.
// End of the generated card header.
// Phase draft ac81b121cbff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SealOfDoom
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
