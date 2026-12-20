// Generated from the card store by `just card header`: notes go below the end marker.
//! Ley Druid {2}{G}
//! Creature — Human Druid, 1/1
//!
//! {T}: Untap target land.
// End of the generated card header.
// Phase draft 90cb7e9e1a78: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeyDruid
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
