// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3.
//! When enchanted creature attacks or blocks, sacrifice this Aura at the beginning of the next
//! cleanup step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE_LATER: Effect = delay(4);

pub static CARD: CardDef = Printed::Cunning
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&SACRIFICE_LATER),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Blocks { what: None },
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&SACRIFICE_LATER)
        .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::Cleanup, Players::EachPlayer).next())
            .effect(&sacrifice(this())),
    ])
    .card();
