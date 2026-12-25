// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Ogre {3}{R}
//! Creature — Ogre, 3/2
//!
//! Whenever this creature attacks alone, it gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread fb891a5ec37b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessOgre
    .abilities(&[Ability::triggered(
        &const { Trigger::attacks_alone(vellum_card::Subject::This, Players::You) },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(3, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
