// Generated from the card store by `just card header`: notes go below the end marker.
//! Shatterstorm {2}{R}{R}
//! Sorcery
//!
//! Destroy all artifacts. They can't be regenerated.
// End of the generated card header.
// Phase draft d9181c1e1d90: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shatterstorm
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::Types(
            Types::ARTIFACT,
        )))),
    ])
    .card();
