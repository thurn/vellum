// Generated from the card store by `just card header`: notes go below the end marker.
//! Stolen Stark Tech {1}{B}
//! Artifact — Equipment
//!
//! Flash
//! When this Equipment enters, attach it to target creature you control. That creature gains
//! indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
//! Equipped creature gets +1/+0.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread a24446f7b53c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StolenStarkTech
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                attach(this(), target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
