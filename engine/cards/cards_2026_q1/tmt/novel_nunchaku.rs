// Generated from the card store by `just card header`: notes go below the end marker.
//! Novel Nunchaku {2}{G}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control. When you do, equipped
//! creature fights up to one target creature an opponent controls. (Each deals damage equal to its
//! power to the other.)
//! Equipped creature gets +1/+1 and has trample.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 796feea602c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NovelNunchaku
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                attach(this(), target()),
                reflexive(Condition::Did, 1),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&fight(Objects::AttachedTo, target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
