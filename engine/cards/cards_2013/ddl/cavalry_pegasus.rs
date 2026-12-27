// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavalry Pegasus {1}{W}
//! Creature — Pegasus, 1/1
//!
//! Flying
//! Whenever this creature attacks, each attacking Human gains flying until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavalryPegasus
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Attacking,
            Filter::Subtype(Subtype::Human),
        ])),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
