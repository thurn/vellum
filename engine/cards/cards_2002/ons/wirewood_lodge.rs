// Generated from the card store by `just card header`: notes go below the end marker.
//! Wirewood Lodge
//! Land
//!
//! {T}: Add {C}.
//! {G}, {T}: Untap target Elf.
// End of the generated card header.
// Phase draft 8baad21b7f9f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WirewoodLodge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Elf),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .card();
