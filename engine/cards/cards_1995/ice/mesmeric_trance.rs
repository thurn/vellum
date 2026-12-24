// Generated from the card store by `just card header`: notes go below the end marker.
//! Mesmeric Trance {1}{U}{U}
//! Enchantment
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! {U}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (unread 71b8b856daa6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MesmericTrance
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::discard(Filter::Any)]))
            .effect(&draw(you(), 1)),
    ])
    .card();
