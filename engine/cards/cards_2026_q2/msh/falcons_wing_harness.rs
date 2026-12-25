// Generated from the card store by `just card header`: notes go below the end marker.
//! Falcon's Wing Harness {1}{U}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +1/+1 and has flying and ward {1}. (Whenever equipped creature becomes
//! the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
//! Equip {2}{U} ({2}{U}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread e3e083e84157, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalconsWingHarness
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
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{2}{U}")),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();
