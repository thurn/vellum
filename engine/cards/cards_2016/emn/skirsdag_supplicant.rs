// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirsdag Supplicant {2}{B}
//! Creature — Human Cleric, 2/3
//!
//! {B}, {T}, Discard a card: Each player loses 2 life.
// End of the generated card header.
// Provisional (unread 89e39f0ea12a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkirsdagSupplicant
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&lose_life(each_player(), 2))])
    .card();
