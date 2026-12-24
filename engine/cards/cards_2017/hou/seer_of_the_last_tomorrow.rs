// Generated from the card store by `just card header`: notes go below the end marker.
//! Seer of the Last Tomorrow {2}{U}
//! Creature — Snake Cleric, 1/4
//!
//! {U}, {T}, Discard a card: Target player mills three cards.
// End of the generated card header.
// Provisional (unread d4f3452d7c0b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeerOfTheLastTomorrow
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::player())
    .effect(&mill(target_player(), 3))])
    .card();
