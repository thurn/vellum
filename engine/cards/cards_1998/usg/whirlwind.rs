// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlwind {2}{G}{G}
//! Sorcery
//!
//! Destroy all creatures with flying.
// End of the generated card header.
// Provisional (unread dd3ffe001a45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Whirlwind
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Keywords(Keywords::FLYING),
    ]))))])
    .card();
