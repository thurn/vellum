// Generated from the card store by `just card header`: notes go below the end marker.
//! Avarice Amulet {4}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0 and has vigilance and "At the beginning of your upkeep, draw a
//! card."
//! Whenever equipped creature dies, target opponent gains control of this Equipment.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvariceAmulet
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::grant(0),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .target(&TargetSpec::opponent())
        .effect(&modify(
            this(),
            &[Modification::ControlBy(&target_player())],
            Duration::Indefinite,
        )),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&draw(you(), 1)),
    ])
    .card();
