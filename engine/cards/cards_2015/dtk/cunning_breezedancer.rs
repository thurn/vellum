// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Breezedancer {4}{W}{U}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever you cast a noncreature spell, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread d6529aabf9ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CunningBreezedancer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
