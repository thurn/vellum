// Generated from the card store by `just card header`: notes go below the end marker.
//! Combustion Technique {1}{R}
//! Instant — Lesson
//!
//! Combustion Technique deals damage equal to 2 plus the number of Lesson cards in your graveyard
//! to target creature. If that creature would die this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const LESSONS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Subtype(Subtype::Lesson),
));

pub static CARD: CardDef = Printed::CombustionTechnique
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Plus(2, &LESSONS),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
