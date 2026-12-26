// Generated from the card store by `just card header`: notes go below the end marker.
//! Thumbscrews {2}
//! Artifact
//!
//! At the beginning of your upkeep, if you have five or more cards in hand, this artifact deals 1
//! damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (unread 0eb0d3ac2dad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thumbscrews
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
