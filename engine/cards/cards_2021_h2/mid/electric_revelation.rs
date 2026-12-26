// Generated from the card store by `just card header`: notes go below the end marker.
//! Electric Revelation {2}{R}
//! Instant
//!
//! As an additional cost to cast this spell, discard a card.
//! Draw two cards.
//! Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost and any
//! additional costs. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElectricRevelation
    .additional_cost(&[CostPart::discard(Filter::Any)])
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{R}"),
        parts: &[],
    }])
    .card();
