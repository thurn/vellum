// Generated from the card store by `just card header`: notes go below the end marker.
//! The Spear of Bashenga {4}{W}
//! Legendary Artifact — Equipment
//!
//! When The Spear of Bashenga enters, if there is no monarch, you become the monarch.
//! Equipped creature gets +2/+2 and has vigilance.
//! Whenever equipped creature attacks the monarch, destroy target tapped nonland permanent that
//! player controls.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::TheSpearOfBashenga
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::NoMonarch)
            .effect(&become_monarch(you())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo).attacking(Players::Monarch)
            },
        )
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Tapped, Filter::Not(&land())]),
            )
            .that_player_controls(),
        )
        .effect(&destroy(target())),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
