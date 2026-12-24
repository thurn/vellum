// Generated from the card store by `just card header`: notes go below the end marker.
//! Gate to Phyrexia {B}{B}
//! Enchantment
//!
//! Sacrifice a creature: Destroy target artifact. Activate only during your upkeep and only once
//! each turn.
// End of the generated card header.
// Provisional (unread c70e666a34f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GateToPhyrexia
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .once_each_turn()
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Step(TurnStep::Upkeep),
        })
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target())),
    ])
    .card();
