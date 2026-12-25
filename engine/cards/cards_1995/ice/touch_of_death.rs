// Generated from the card store by `just card header`: notes go below the end marker.
//! Touch of Death {2}{B}
//! Sorcery
//!
//! Touch of Death deals 1 damage to target player or planeswalker. You gain 1 life.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread 5901aaadf895, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TouchOfDeath
    .abilities(&[
        Ability::spell()
            .joined(&[vellum_card::Join::Stop, vellum_card::Join::Stop])
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&sequence(&[
                deal_damage_to_any_target(1),
                gain_life(you(), 1),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
