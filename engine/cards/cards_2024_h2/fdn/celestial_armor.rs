// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Armor {2}{W}
//! Artifact — Equipment
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this Equipment enters, attach it to target creature you control. That creature gains
//! hexproof and indestructible until end of turn.
//! Equipped creature gets +2/+0 and has flying.
//! Equip {3}{W} ({3}{W}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialArmor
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
                    &[Modification::AddKeywords(
                        Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                    )],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::equip(mana("{3}{W}")),
    ])
    .card();
