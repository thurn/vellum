// Generated from the card store by `just card header`: notes go below the end marker.
//! Sulfurous Blast {2}{R}{R}
//! Instant
//!
//! Sulfurous Blast deals 2 damage to each creature and each player. If you cast this spell during
//! your main phase, Sulfurous Blast deals 3 damage to each creature and each player instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MAIN_PHASE: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

pub static CARD: CardDef = Printed::SulfurousBlast
    .abilities(&[Ability::spell().effect(&if_else(
        MAIN_PHASE,
        &Effect::DealDamage {
            to: Recipients::Both(Players::EachPlayer, permanents(creature())),
            amount: Amount::Fixed(3),
        },
        &Effect::DealDamage {
            to: Recipients::Both(Players::EachPlayer, permanents(creature())),
            amount: Amount::Fixed(2),
        },
    ))])
    .card();
