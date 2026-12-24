// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbed Bloodletter {1}{B}
//! Artifact — Equipment
//!
//! Flash
//! When this Equipment enters, attach it to target creature you control. That creature gains wither
//! until end of turn. (It deals damage to creatures in the form of -1/-1 counters.)
//! Equipped creature gets +1/+2.
//! Equip {2}
// End of the generated card header.
// Provisional (unread e8e0a1dfb7cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbedBloodletter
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
                    &[Modification::AddKeywords(Keywords::WITHER)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
