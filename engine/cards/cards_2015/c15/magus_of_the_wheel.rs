// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Wheel {2}{R}
//! Creature — Human Wizard, 3/3
//!
//! {1}{R}, {T}, Sacrifice this creature: Each player discards their hand, then draws seven cards.
// End of the generated card header.
// Provisional (unread 9bb45fe48b42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheWheel
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&sequence(&[
        discard_cards(hand_of(&each_player())),
        draw(each_player(), 7),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
