// Generated from the card store by `just card header`: notes go below the end marker.
//! Chieftain en-Dal {1}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! Whenever this creature attacks, attacking creatures gain first strike until end of turn.
// End of the generated card header.
// Provisional (unread 395818b7b311, rulings, ui): `just set debt` says what is left to settle.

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
