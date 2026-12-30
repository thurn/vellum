// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Universe {6}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Exchange life totals with target opponent. Activate only during
//! your upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorUniverse
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .target(&TargetSpec::opponent())
            .effect(&exchange_life(target_player())),
    ])
    .card();
