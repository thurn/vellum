// Generated from the card store by `just card header`: notes go below the end marker.
//! Jinxed Idol {2}
//! Artifact
//!
//! At the beginning of your upkeep, this artifact deals 2 damage to you.
//! Sacrifice a creature: Target opponent gains control of this artifact.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JinxedIdol
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 2)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(creature())]))
            .target(&TargetSpec::opponent())
            .effect(&modify(
                this(),
                &[Modification::ControlBy(&target_player())],
                Duration::Indefinite,
            )),
    ])
    .card();
