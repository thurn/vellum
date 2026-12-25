// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Blade {2}
//! Artifact — Equipment
//!
//! Flash
//! When this Equipment enters, attach it to target creature you control. If that creature is an
//! Assassin, it gains deathtouch until end of turn.
//! Equipped creature gets +1/+0 and has first strike.
//! Equip {2}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiddenBlade
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                attach(this(), target()),
                if_then(
                    Condition::Is(target(), Filter::Subtype(Subtype::Assassin)),
                    &modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
