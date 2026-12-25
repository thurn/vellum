// Generated from the card store by `just card header`: notes go below the end marker.
//! Wargate {X}{G}{W}{U}
//! Sorcery
//!
//! Search your library for a permanent card with mana value X or less, put it onto the battlefield,
//! then shuffle.
// End of the generated card header.
// Provisional (unread fdd2a438d434, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wargate
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[Filter::Types(Types::PERMANENT), mana_value_at_most_x()]),
        Found::OntoBattlefield,
    ))])
    .card();
