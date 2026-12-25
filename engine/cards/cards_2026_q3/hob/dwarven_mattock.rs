// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Mattock {2}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target Dwarf you control.
//! Equipped creature gets +2/+2 and has ward {1}. (Whenever equipped creature becomes the target of
//! a spell or ability an opponent controls, counter it unless that player pays {1}.)
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread c24d16f9a5b8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenMattock
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Dwarf),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();
