// Generated from the card store by `just card header`: notes go below the end marker.
//! Malamet Scythe {2}{G}
//! Artifact — Equipment
//!
//! Flash
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +2/+2.
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft d3ea59b7694f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalametScythe
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::equip(mana("{4}")),
    ])
    .card();
