// Generated from the card store by `just card header`: notes go below the end marker.
//! Ripchain Razorkin {3}{R}
//! Creature — Human Berserker, 5/3
//!
//! Reach
//! {2}{R}, Sacrifice a land: Draw a card.
// End of the generated card header.
// Provisional (unread 60dfd14016f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RipchainRazorkin
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{R}"),
        &[CostPart::sacrifice(Filter::Types(Types::LAND))],
    ))
    .effect(&draw(you(), 1))])
    .card();
