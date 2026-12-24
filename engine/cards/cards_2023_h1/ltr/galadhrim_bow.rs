// Generated from the card store by `just card header`: notes go below the end marker.
//! Galadhrim Bow {2}{G}
//! Artifact — Equipment
//!
//! Flash
//! When this Equipment enters, attach it to target creature you control. Untap that creature.
//! Equipped creature gets +1/+2 and has reach.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 59f6c8dcb4dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaladhrimBow
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                attach(this(), target()),
                Effect::Untap(target()),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 2),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
