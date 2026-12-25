// Generated from the card store by `just card header`: notes go below the end marker.
//! Lunk Errant {5}{R}
//! Creature — Giant Warrior, 4/4
//!
//! Whenever this creature attacks alone, it gets +1/+1 and gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 101490cb9c34, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LunkErrant
    .abilities(&[Ability::triggered(
        &const { Trigger::attacks_alone(vellum_card::Subject::This, Players::You) },
    )
    .effect(&modify(
        this(),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
