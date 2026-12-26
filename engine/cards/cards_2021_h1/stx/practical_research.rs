// Generated from the card store by `just card header`: notes go below the end marker.
//! Practical Research {3}{U}{R}
//! Instant
//!
//! Draw four cards. Then discard two cards unless you discard an instant or sorcery card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PracticalResearch
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 4),
        unless(
            &discard(you(), 2),
            you(),
            Cost::part(&CostPart::discard(instant_or_sorcery())),
        ),
    ]))])
    .card();
