// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmatic Insight {R}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard a land card.
//! Draw two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmaticInsight
    .additional_cost(&[CostPart::discard(Filter::Types(Types::LAND))])
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
