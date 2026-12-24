// Generated from the card store by `just card header`: notes go below the end marker.
//! Life Chisel {4}
//! Artifact
//!
//! Sacrifice a creature: You gain life equal to the sacrificed creature's toughness. Activate only
//! during your upkeep.
// End of the generated card header.
// Provisional (unread d8ded1c84337, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifeChisel
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Step(TurnStep::Upkeep),
        })
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
        }),
    ])
    .card();
