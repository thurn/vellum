// Generated from the card store by `just card header`: notes go below the end marker.
//! Due Respect {1}{W}
//! Instant
//!
//! Permanents enter tapped this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TAPPED: Replacement = Replacement::enter_tapped(&Filter::Any);

pub static CARD: CardDef = Printed::DueRespect
    .abilities(&[Ability::spell().effect(&sequence(&[
        replace_until(&TAPPED, Duration::EndOfTurn),
        draw(you(), 1),
    ]))])
    .card();
