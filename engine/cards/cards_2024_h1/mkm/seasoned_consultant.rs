// Generated from the card store by `just card header`: notes go below the end marker.
//! Seasoned Consultant {1}{W}
//! Creature — Human Detective, 1/3
//!
//! Whenever you attack with three or more creatures, this creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 8ca73664de96: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeasonedConsultant
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        creature(),
        Declared::at_least(3),
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
