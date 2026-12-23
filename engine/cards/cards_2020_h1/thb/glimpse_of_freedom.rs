// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimpse of Freedom {1}{U}
//! Instant
//!
//! Draw a card.
//! Escape—{2}{U}, Exile five other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Phase draft 50398d34f795: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlimpseOfFreedom
    .abilities(&[Ability::spell().effect(&draw(you(), 1)), Ability::escape()])
    .casting(&[CastingOption::Escape {
        cost: mana("{2}{U}"),
        parts: &[CostPart::exile_other(5, Zone::Graveyard, Filter::Any)],
    }])
    .card();
