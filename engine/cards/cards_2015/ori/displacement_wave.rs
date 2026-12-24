// Generated from the card store by `just card header`: notes go below the end marker.
//! Displacement Wave {X}{U}{U}
//! Sorcery
//!
//! Return all nonland permanents with mana value X or less to their owners' hands.
// End of the generated card header.
// Provisional (unread c3e836a2717a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisplacementWave
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            mana_value_at_most_x(),
        ])))),
    ])
    .card();
