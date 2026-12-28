// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinned Vision {1}{U/R}
//! Instant
//!
//! Draw a card. If this spell wasn't cast from your hand, draw two cards instead.
//! Flashback—{1}{U/R}{U/R}, Discard a card. (You may cast this card from your graveyard for its
//! flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwinnedVision
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::CastFrom(Objects::This, Zone::Hand),
        &draw(you(), 1),
        &draw(you(), 2),
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{U/R}{U/R}"),
        parts: &[CostPart::discard(Filter::Any)],
    }])
    .card();
