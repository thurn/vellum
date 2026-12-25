// Generated from the card store by `just card header`: notes go below the end marker.
//! Escape Detection {1}{U}{U}
//! Instant
//!
//! Freerunning—Return a blue creature you control to its owner's hand. (You may cast this spell for
//! its freerunning cost if you dealt combat damage to a player this turn with an Assassin or
//! commander.)
//! Return target creature to its owner's hand.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EscapeDetection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)]))])
    .casting(&[CastingOption::keyed_parts(
        CostKeyword::Freerunning,
        &[CostPart::return_to_hand(Filter::All(&[
            Filter::Colors(Colors::BLUE),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))],
    )])
    .card();
