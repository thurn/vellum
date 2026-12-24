// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimpse of Freedom {1}{U}
//! Instant
//!
//! Draw a card.
//! Escape—{2}{U}, Exile five other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Provisional (unread 50398d34f795, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlimpseOfFreedom
    .abilities(&[Ability::spell().effect(&draw(you(), 1)), Ability::escape()])
    .casting(&[CastingOption::Escape {
        cost: mana("{2}{U}"),
        parts: &[CostPart::exile_other(5, Zone::Graveyard, Filter::Any)],
    }])
    .card();
