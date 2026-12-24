// Generated from the card store by `just card header`: notes go below the end marker.
//! Soratami Savant {2}{U}{U}
//! Creature — Moonfolk Wizard, 2/2
//!
//! Flying
//! {3}, Return a land you control to its owner's hand: Counter target spell unless its controller
//! pays {3}.
// End of the generated card header.
// Provisional (unread 83c2a92b786a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoratamiSavant
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[CostPart::return_to_hand(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))],
    ))
    .target(&TargetSpec::spell())
    .effect(&unless_its_controller_pays(&counter(target()), mana("{3}")))])
    .card();
