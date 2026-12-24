// Generated from the card store by `just card header`: notes go below the end marker.
//! Forced March {X}{B}{B}{B}
//! Sorcery
//!
//! Destroy all creatures with mana value X or less.
// End of the generated card header.
// Provisional (unread 75174ed3b870, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForcedMarch
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        mana_value_at_most_x(),
    ]))))])
    .card();
