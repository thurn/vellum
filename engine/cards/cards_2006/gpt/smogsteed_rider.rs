// Generated from the card store by `just card header`: notes go below the end marker.
//! Smogsteed Rider {2}{B}{B}
//! Creature — Human Wizard, 2/2
//!
//! Whenever this creature attacks, each other attacking creature gains fear until end of turn.
//! (They can't be blocked except by artifact creatures and/or black creatures.)
// End of the generated card header.
// Phase draft 837dfde38eb6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmogsteedRider
    .abilities(&[whenever_attacks(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))),
        &[Modification::AddKeywords(Keywords::FEAR)],
        Duration::EndOfTurn,
    ))])
    .card();
