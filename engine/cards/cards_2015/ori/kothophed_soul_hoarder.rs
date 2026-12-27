// Generated from the card store by `just card header`: notes go below the end marker.
//! Kothophed, Soul Hoarder {4}{B}{B}
//! Legendary Creature — Demon, 6/6
//!
//! Flying
//! Whenever a permanent owned by another player is put into a graveyard from the battlefield, you
//! draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::KothophedSoulHoarder
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::PutIntoGraveyard {
            from: Some(Zone::Battlefield),
        },
        Subject::A(Filter::Owned(&Players::EachOpponent)),
    ))
    .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
