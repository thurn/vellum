// Generated from the card store by `just card header`: notes go below the end marker.
//! Auriok Transfixer {W}
//! Creature — Human Scout, 1/1
//!
//! {W}, {T}: Tap target artifact.
// End of the generated card header.
// Phase draft 124027ff2159: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuriokTransfixer
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&Effect::Tap(target()))],
    )
    .card();
