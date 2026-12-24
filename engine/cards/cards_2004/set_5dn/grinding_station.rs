// Generated from the card store by `just card header`: notes go below the end marker.
//! Grinding Station {2}
//! Artifact
//!
//! {T}, Sacrifice an artifact: Target player mills three cards.
//! Whenever an artifact enters, you may untap this artifact.
// End of the generated card header.
// Provisional (unread 850a7ddb10b4, rulings, ui): `just set debt` says what is left to settle.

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
