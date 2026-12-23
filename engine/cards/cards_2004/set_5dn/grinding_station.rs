// Generated from the card store by `just card header`: notes go below the end marker.
//! Grinding Station {2}
//! Artifact
//!
//! {T}, Sacrifice an artifact: Target player mills three cards.
//! Whenever an artifact enters, you may untap this artifact.
// End of the generated card header.
// Phase draft 850a7ddb10b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrindingStation
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
        ]))
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 3)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();
