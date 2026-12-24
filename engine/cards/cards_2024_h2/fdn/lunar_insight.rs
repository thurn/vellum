// Generated from the card store by `just card header`: notes go below the end marker.
//! Lunar Insight {2}{U}
//! Sorcery
//!
//! Draw a card for each different mana value among nonland permanents you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NONLAND: Objects = permanents(Filter::All(&[nonland(), yours()]));

pub static CARD: CardDef = Printed::LunarInsight
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Distinct(Quality::ManaValue, &NONLAND),
    })])
    .card();
