// Generated from the card store by `just card header`: notes go below the end marker.
//! Creative Outburst {3}{U}{U}{R}{R}
//! Instant
//!
//! Creative Outburst deals 5 damage to any target. Look at the top five cards of your library. Put
//! one of them into your hand and the rest on the bottom of your library in a random order.
//! {U/R}{U/R}, Discard this card: Create a Treasure token.
// End of the generated card header.
// Provisional (unread fd26febc2665, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::CreativeOutburst
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(5),
                dig(you(), 5, taken_into_hand(1), LibraryOrder::Random),
            ])),
        Ability::activated(Cost::of(mana("{U/R}{U/R}"), &[CostPart::DISCARD]))
            .in_hand()
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
