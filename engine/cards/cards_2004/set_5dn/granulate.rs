// Generated from the card store by `just card header`: notes go below the end marker.
//! Granulate {2}{R}{R}
//! Sorcery
//!
//! Destroy each nonland artifact with mana value 4 or less.
// End of the generated card header.
// Provisional (unread c43a5eb36b47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Granulate
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Not(&Filter::Types(Types::LAND)),
        mana_value_at_most(4),
    ]))))])
    .card();
