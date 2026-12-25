// Generated from the card store by `just card header`: notes go below the end marker.
//! Slate of Ancestry {4}
//! Artifact
//!
//! {4}, {T}, Discard your hand: Draw a card for each creature you control.
// End of the generated card header.
// Provisional (unread f30344c9bbb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlateOfAncestry
    .abilities(&[Ability::activated(Cost::of(
        mana("{4}"),
        &[CostPart::TAP, CostPart::DiscardHand],
    ))
    .effect(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();
