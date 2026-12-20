// Generated from the card store by `just card header`: notes go below the end marker.
//! Nectar Faerie {1}{B}
//! Creature — Faerie Wizard, 1/1
//!
//! Flying
//! {B}, {T}: Target Faerie or Elf gains lifelink until end of turn. (Damage dealt by the creature
//! also causes its controller to gain that much life.)
// End of the generated card header.
// Phase draft 20c5dbf618db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NectarFaerie
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Faerie),
                    Filter::Subtype(Subtype::Elf),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
