// Generated from the card store by `just card header`: notes go below the end marker.
//! Innocent Bystander {1}{R}
//! Creature — Goblin Citizen, 2/1
//!
//! Whenever this creature is dealt 3 or more damage, investigate. (Create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::InnocentBystander
    .abilities(&[
        Ability::triggered(&Trigger::is_dealt_at_least(Subject::This, 3)).effect(&investigate()),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
