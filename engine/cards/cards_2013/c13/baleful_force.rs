// Generated from the card store by `just card header`: notes go below the end marker.
//! Baleful Force {5}{B}{B}{B}
//! Creature — Elemental, 7/7
//!
//! At the beginning of each upkeep, you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (unread afe9a4937d72, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalefulForce
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
