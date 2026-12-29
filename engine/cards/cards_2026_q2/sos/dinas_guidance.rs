// Generated from the card store by `just card header`: notes go below the end marker.
//! Dina's Guidance {1}{B}{G}
//! Instant
//!
//! Search your library for a creature card, reveal it, put it into your hand or graveyard, then
//! shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DinasGuidance
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::CREATURE),
        Found::RevealToHandOrGraveyard,
    ))])
    .card();
