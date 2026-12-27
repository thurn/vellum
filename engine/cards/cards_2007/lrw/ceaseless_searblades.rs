// Generated from the card store by `just card header`: notes go below the end marker.
//! Ceaseless Searblades {3}{R}
//! Creature — Elemental Warrior, 2/4
//!
//! Whenever you activate an ability of an Elemental, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CeaselessSearblades
    .abilities(&[Ability::triggered(&Trigger::activates_any_ability_of(
        Players::You,
        Filter::Subtype(Subtype::Elemental),
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
