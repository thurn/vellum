// Generated from the card store by `just card header`: notes go below the end marker.
//! Vash, Freelance Archaeologist {1}{B}{G}
//! Legendary Creature — Human Rogue Scientist, 2/4
//!
//! At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put
//! it into your graveyard.)
//! Whenever a card leaves your graveyard, draw a card. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread aec8872475a3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VashFreelanceArchaeologist
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&surveil(you(), 1)),
        Ability::triggered(&const { Trigger::leaves_graveyard(Players::You, Filter::Any) })
            .triggers_once_each_turn()
            .effect(&draw(you(), 1)),
    ])
    .card();
