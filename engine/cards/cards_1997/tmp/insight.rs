// Generated from the card store by `just card header`: notes go below the end marker.
//! Insight {2}{U}
//! Enchantment
//!
//! Whenever an opponent casts a green spell, you draw a card.
// End of the generated card header.
// Provisional (unread 6f673753cc72, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Insight
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Colors(Colors::GREEN),
    ))
    .effect(&draw(you(), 1))])
    .wordings(&[Wording::of(0).says_you()])
    .card();
