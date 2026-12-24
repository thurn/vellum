// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrow-Blade {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! Whenever equipped creature blocks or becomes blocked by a creature, that creature loses all
//! abilities until end of turn.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread b3b5f6f0446f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrowBlade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BlocksOrBecomesBlocked {
                        by: Some(&Filter::Types(Types::CREATURE)),
                    },
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&modify(
            Objects::TriggeredOn,
            &[Modification::LoseAllAbilities],
            Duration::EndOfTurn,
        )),
        Ability::equip(mana("{1}")),
    ])
    .card();
