// Generated from the card store by `just card header`: notes go below the end marker.
//! Owlin Historian {2}{W}
//! Creature — Bird Cleric, 2/3
//!
//! Flying
//! When this creature enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
//! Whenever one or more cards leave your graveyard, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread ac9319316437, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OwlinHistorian
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&surveil(you(), 1)),
        Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
