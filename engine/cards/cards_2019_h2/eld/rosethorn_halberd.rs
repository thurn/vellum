// Generated from the card store by `just card header`: notes go below the end marker.
//! Rosethorn Halberd {G}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target non-Human creature you control.
//! Equipped creature gets +2/+1.
//! Equip {5} ({5}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 5f511beedfb3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RosethornHalberd
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Human)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip(mana("{5}")),
    ])
    .card();
