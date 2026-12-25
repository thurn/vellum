// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantom Blade {4}{B}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to up to one target creature you control. Destroy up to
//! one other target creature.
//! Equipped creature gets +1/+1 and has menace. (It can't be blocked except by two or more
//! creatures.)
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantomBlade
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .targeting(&[
                TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()),
                TargetSpec::up_to_one(TargetKind::Permanent, creature()).distinct(),
            ])
            .effect(&sequence(&[
                attach(this(), target()),
                destroy(nth_target(1)),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
