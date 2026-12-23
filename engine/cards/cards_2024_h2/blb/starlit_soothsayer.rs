// Generated from the card store by `just card header`: notes go below the end marker.
//! Starlit Soothsayer {2}{B}
//! Creature — Bat Cleric, 2/2
//!
//! Flying
//! At the beginning of your end step, if you gained or lost life this turn, surveil 1. (Look at the
//! top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarlitSoothsayer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Any(&[
                Condition::GainedLifeThisTurn(Players::You),
                Condition::LostLifeThisTurn(Players::You),
            ]))
            .effect(&surveil(you(), 1)),
    ])
    .card();
