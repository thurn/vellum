// Generated from the card store by `just card header`: notes go below the end marker.
//! Skystinger {2}{G}
//! Creature — Insect Warrior, 3/3
//!
//! Reach
//! Whenever this creature blocks a creature with flying, this creature gets +5/+0 until end of
//! turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skystinger
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::blocks_a(&Filter::All(&[
        creature(),
        Filter::Keywords(Keywords::FLYING),
    ])))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(5, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
