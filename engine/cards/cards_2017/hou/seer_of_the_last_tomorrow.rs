// Generated from the card store by `just card header`: notes go below the end marker.
//! Seer of the Last Tomorrow {2}{U}
//! Creature — Snake Cleric, 1/4
//!
//! {U}, {T}, Discard a card: Target player mills three cards.
// End of the generated card header.
// Phase draft d4f3452d7c0b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeerOfTheLastTomorrow
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::player())
    .effect(&mill(target_player(), 3))])
    .card();
