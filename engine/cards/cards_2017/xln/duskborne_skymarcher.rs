// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskborne Skymarcher {W}
//! Creature — Vampire Cleric, 1/1
//!
//! Flying
//! {W}, {T}: Target attacking Vampire gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 02eb91f96dc5, rulings, ui): `just set debt` says what is left to settle.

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
