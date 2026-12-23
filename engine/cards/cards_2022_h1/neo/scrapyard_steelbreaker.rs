// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrapyard Steelbreaker {3}{R}
//! Artifact Creature — Human Warrior, 3/4
//!
//! {1}, Sacrifice another artifact: This creature gets +2/+1 until end of turn.
// End of the generated card header.
// Phase draft b26cb53c37a1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrapyardSteelbreaker
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT))],
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
