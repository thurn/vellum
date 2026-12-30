// Generated from the card store by `just card header`: notes go below the end marker.
//! Jinxed Ring {2}
//! Artifact
//!
//! Whenever a nontoken permanent is put into your graveyard from the battlefield, this artifact
//! deals 1 damage to you.
//! Sacrifice a creature: Target opponent gains control of this artifact. (This effect lasts
//! indefinitely.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::JinxedRing
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::PutIntoGraveyard {
                        from: Some(Zone::Battlefield),
                    },
                    Subject::A(Filter::Not(&Filter::Token)),
                )
                .whose(Players::You)
            },
        )
        .effect(&deal_damage_to(you(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(creature())]))
            .target(&TargetSpec::opponent())
            .effect(&modify(
                this(),
                &[Modification::ControlBy(&target_player())],
                Duration::Indefinite,
            )),
    ])
    .card();
