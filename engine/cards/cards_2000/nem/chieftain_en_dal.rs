// Generated from the card store by `just card header`: notes go below the end marker.
//! Chieftain en-Dal {1}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! Whenever this creature attacks, attacking creatures gain first strike until end of turn.
// End of the generated card header.
// Phase draft 395818b7b311: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChieftainEnDal
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
