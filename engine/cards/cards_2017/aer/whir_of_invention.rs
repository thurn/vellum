// Generated from the card store by `just card header`: notes go below the end marker.
//! Whir of Invention {X}{U}{U}{U}
//! Instant
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! Search your library for an artifact card with mana value X or less, put it onto the battlefield,
//! then shuffle.
// End of the generated card header.
// Provisional (unread 71c4e0d294fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhirOfInvention
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_most_x()]),
        Found::OntoBattlefield,
    ))])
    .card();
