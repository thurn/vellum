// Generated from the card store by `just card header`: notes go below the end marker.
//! Organic Extinction {8}{W}{W}
//! Sorcery
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! Destroy all nonartifact creatures.
// End of the generated card header.
// Provisional (unread 2712fd61cd0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrganicExtinction
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Types(Types::ARTIFACT)),
    ]))))])
    .card();
