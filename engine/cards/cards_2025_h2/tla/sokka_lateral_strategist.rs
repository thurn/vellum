// Generated from the card store by `just card header`: notes go below the end marker.
//! Sokka, Lateral Strategist {1}{W/U}{W/U}
//! Legendary Creature — Human Warrior Ally, 2/4
//!
//! Vigilance
//! Whenever Sokka and at least one other creature attack, draw a card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::SokkaLateralStrategist
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::attacks_with(
        Subject::This,
        Declared::at_least(2),
        Players::You,
    ))
    .effect(&draw(you(), 1))])
    .card();
