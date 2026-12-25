// Generated from the card store by `just card header`: notes go below the end marker.
//! Eagle Vision {4}{U}
//! Sorcery
//!
//! Freerunning {1}{U} (You may cast this spell for its freerunning cost if you dealt combat damage
//! to a player this turn with an Assassin or commander.)
//! Draw three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EagleVision
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .casting(&[CastingOption::keyed(
        CostKeyword::Freerunning,
        mana("{1}{U}"),
    )])
    .card();
