// Generated from the card store by `just card header`: notes go below the end marker.
//! Misty Knight, Hero for Hire {1}{R}
//! Legendary Creature — Human Detective Hero, 3/1
//!
//! {2}, {T}, Discard a card: Draw a card for each card you've discarded this turn.
// End of the generated card header.
// Provisional (unread 6ef3eb4bb45d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistyKnightHeroForHire
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&Effect::Draw {
        player: you(),
        count: Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
    })])
    .card();
