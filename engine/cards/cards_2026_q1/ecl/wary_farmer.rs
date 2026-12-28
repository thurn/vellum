// Generated from the card store by `just card header`: notes go below the end marker.
//! Wary Farmer {1}{G/W}{G/W}
//! Creature — Kithkin Citizen, 3/3
//!
//! At the beginning of your end step, if another creature entered the battlefield under your
//! control this turn, surveil 1. (Look at the top card of your library. You may put it into your
//! graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_CREATURE: Filter = creature();

pub static CARD: CardDef = Printed::WaryFarmer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::EnteredThisTurnUnder {
                players: Players::You,
                filter: &A_CREATURE,
                another: true,
            })
            .effect(&surveil(you(), 1)),
    ])
    .card();
