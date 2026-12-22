// Generated from the card store by `just card header`: notes go below the end marker.
//! Organic Extinction {8}{W}{W}
//! Sorcery
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! Destroy all nonartifact creatures.
// End of the generated card header.
// Phase draft 2712fd61cd0f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrganicExtinction
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Types(Types::ARTIFACT)),
    ]))))])
    .card();
