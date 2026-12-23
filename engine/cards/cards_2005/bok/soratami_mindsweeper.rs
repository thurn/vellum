// Generated from the card store by `just card header`: notes go below the end marker.
//! Soratami Mindsweeper {3}{U}
//! Creature — Moonfolk Wizard, 1/4
//!
//! Flying
//! {2}, Return a land you control to its owner's hand: Target player mills two cards.
// End of the generated card header.
// Phase draft 92cea8435c11: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoratamiMindsweeper
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::return_to_hand(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))],
    ))
    .target(&TargetSpec::player())
    .effect(&mill(target_player(), 2))])
    .card();
