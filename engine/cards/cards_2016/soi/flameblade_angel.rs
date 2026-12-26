// Generated from the card store by `just card header`: notes go below the end marker.
//! Flameblade Angel {4}{R}{R}
//! Creature — Angel, 4/4
//!
//! Flying
//! Whenever a source an opponent controls deals damage to you or a permanent you control, you may
//! have this creature deal 1 damage to that source's controller.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamebladeAngel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to_or_permanent(
        vellum_card::Subject::A(Filter::Whose(&Players::EachOpponent)),
        Players::You,
        false,
    ))
    .effect(&may(
        you(),
        &deal_damage_to(controller_of(Objects::TriggeredOn), 1),
    ))])
    .card();
