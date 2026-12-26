// Generated from the card store by `just card header`: notes go below the end marker.
//! Life Goes On {G}
//! Instant
//!
//! You gain 4 life. If a creature died this turn, you gain 8 life instead.
// End of the generated card header.
// Provisional (unread aed8927d2af1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifeGoesOn
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &gain_life(you(), 8),
        &gain_life(you(), 4),
    ))])
    .card();
