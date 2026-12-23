// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost Tactician {4}{W}
//! Creature — Spirit Spellshaper, 2/5
//!
//! {W}, {T}, Discard a card: Creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 7296433c21a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostTactician
    .abilities(&[Ability::activated(Cost::of(
        mana("{W}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
