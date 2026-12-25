// Generated from the card store by `just card header`: notes go below the end marker.
//! Rush of Knowledge {4}{U}
//! Sorcery
//!
//! Draw cards equal to the greatest mana value among permanents you control.
// End of the generated card header.
// Provisional (unread e216142179ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RushOfKnowledge
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Greatest(Stat::ManaValue, &permanents(Filter::Whose(&Players::You))),
    })])
    .card();
