// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskborne Skymarcher {W}
//! Creature — Vampire Cleric, 1/1
//!
//! Flying
//! {W}, {T}: Target attacking Vampire gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 02eb91f96dc5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskborneSkymarcher
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Vampire), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
