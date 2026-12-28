// Generated from the card store by `just card header`: notes go below the end marker.
//! Michiko Konda, Truth Seeker {3}{W}
//! Legendary Creature — Human Advisor, 2/2
//!
//! Whenever a source an opponent controls deals damage to you, that player sacrifices a permanent
//! of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MichikoKondaTruthSeeker
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to(
        vellum_card::Subject::A(Filter::Whose(&Players::EachOpponent)),
        Players::You,
        false,
    ))
    .effect(&sacrifice_chosen(
        controller_of(Objects::TriggeredOn),
        Filter::Any,
        1,
    ))])
    .card();
