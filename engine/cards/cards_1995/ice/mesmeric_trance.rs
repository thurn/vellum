// Generated from the card store by `just card header`: notes go below the end marker.
//! Mesmeric Trance {1}{U}{U}
//! Enchantment
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! {U}, Discard a card: Draw a card.
// End of the generated card header.
// Phase draft 71b8b856daa6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MesmericTrance
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::discard(Filter::Any)]))
            .effect(&draw(you(), 1)),
    ])
    .card();
