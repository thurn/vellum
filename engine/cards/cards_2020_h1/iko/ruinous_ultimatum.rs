// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruinous Ultimatum {R}{R}{W}{W}{W}{B}{B}
//! Sorcery
//!
//! Destroy all nonland permanents your opponents control.
// End of the generated card header.
// Phase draft 412796130753: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinousUltimatum
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Not(&Filter::Types(Types::LAND)),
        Filter::Whose(&Players::EachOpponent),
    ]))))])
    .card();
