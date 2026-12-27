// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaze of Granite {X}{B}{B}{G}
//! Sorcery
//!
//! Destroy each nonland permanent with mana value X or less.
// End of the generated card header.
// Provisional (unread cdd0e5ad0f72, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GazeOfGranite
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Not(&Filter::Types(Types::LAND)),
        mana_value_at_most_x(),
    ]))))])
    .card();
