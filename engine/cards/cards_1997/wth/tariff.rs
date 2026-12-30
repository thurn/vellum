// Generated from the card store by `just card header`: notes go below the end marker.
//! Tariff {1}{W}
//! Sorcery
//!
//! Each player sacrifices the creature they control with the greatest mana value unless they pay
//! that creature's mana cost. If two or more creatures a player controls are tied for greatest,
//! that player chooses one.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tariff
    .abilities(&[Ability::spell().effect(&pay_its_mana_cost_or_sacrifice(
        Players::EachPlayer,
        Filter::GreatestOfController(Stat::ManaValue, Types::CREATURE),
    ))])
    .card();
