// Generated from the card store by `just card header`: notes go below the end marker.
//! Encampment Keeper {W}
//! Creature — Dog, 1/1
//!
//! First strike
//! {7}{W}, {T}, Sacrifice this creature: Creatures you control get +2/+2 until end of turn.
// End of the generated card header.
// Phase draft aa1e4e136950: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EncampmentKeeper
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{7}{W}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
