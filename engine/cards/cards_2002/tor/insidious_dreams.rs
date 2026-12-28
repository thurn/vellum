// Generated from the card store by `just card header`: notes go below the end marker.
//! Insidious Dreams {3}{B}
//! Instant
//!
//! As an additional cost to cast this spell, discard X cards.
//! Search your library for X cards, then shuffle and put those cards on top in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsidiousDreams
    .additional_cost(&[CostPart::discard_x()])
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: Filter::Any,
        count: Amount::X,
        found: Found::OnTopAfterShuffle,
    })])
    .card();
