// Generated from the card store by `just card header`: notes go below the end marker.
//! Maul of the Skyclaves {2}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +2/+2 and has flying and first strike.(It deals combat damage before
//! creatures without first strike.)
//! Equip {2}{W}{W}
// End of the generated card header.
// Phase draft 21b60dd7898c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaulOfTheSkyclaves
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
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE)),
            ],
        }),
        Ability::equip(mana("{2}{W}{W}")),
    ])
    .card();
