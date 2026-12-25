// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Disciple {1}{W}
//! Creature — Bird Cleric, 1/1
//!
//! Flying, first strike
//! Whenever you cast a historic spell, this creature gets +1/+1 until end of turn. (Artifacts,
//! legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 1c5d677a47bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerraDisciple
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic)).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
