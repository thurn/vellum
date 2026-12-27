// Generated from the card store by `just card header`: notes go below the end marker.
//! Thieves' Fortune {2}{U}
//! Kindred Instant — Rogue
//!
//! Prowl {U} (You may cast this for its prowl cost if you dealt combat damage to a player this turn
//! with a Rogue.)
//! Look at the top four cards of your library. Put one of them into your hand and the rest on the
//! bottom of your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CostKeyword;

pub static CARD: CardDef = Printed::ThievesFortune
    .abilities(&[Ability::spell().effect(&dig(you(), 4, taken_into_hand(1), LibraryOrder::Any))])
    .casting(&[CastingOption::keyed(CostKeyword::Prowl, mana("{U}"))])
    .card();
