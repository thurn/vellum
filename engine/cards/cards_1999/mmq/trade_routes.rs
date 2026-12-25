// Generated from the card store by `just card header`: notes go below the end marker.
//! Trade Routes {1}{U}
//! Enchantment
//!
//! {1}: Return target land you control to its owner's hand.
//! {1}, Discard a land card: Draw a card.
// End of the generated card header.
// Provisional (unread b2207b4a93e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TradeRoutes
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::discard(Filter::Types(Types::LAND))],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
