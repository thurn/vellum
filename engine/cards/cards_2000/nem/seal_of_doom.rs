// Generated from the card store by `just card header`: notes go below the end marker.
//! Seal of Doom {2}{B}
//! Enchantment
//!
//! Sacrifice this enchantment: Destroy target nonblack creature. It can't be regenerated.
// End of the generated card header.
// Provisional (unread ac81b121cbff, rulings, ui): `just set debt` says what is left to settle.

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
