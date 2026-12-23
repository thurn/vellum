// Generated from the card store by `just card header`: notes go below the end marker.
//! Blasting Station {3}
//! Artifact
//!
//! {T}, Sacrifice a creature: This artifact deals 1 damage to any target.
//! Whenever a creature enters, you may untap this artifact.
// End of the generated card header.
// Phase draft 17211c20d6ee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlastingStation
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();
