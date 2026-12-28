// Generated from the card store by `just card header`: notes go below the end marker.
//! Culling Sun {2}{W}{W}{B}
//! Sorcery
//!
//! Destroy each creature with mana value 3 or less.
// End of the generated card header.
// Provisional (unread d95da5cb3e3a, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CullingSun
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        mana_value_at_most(3),
    ]))))])
    .card();
