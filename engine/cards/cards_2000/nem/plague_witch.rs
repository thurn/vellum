// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Witch {1}{B}
//! Creature — Elf Spellshaper, 1/1
//!
//! {B}, {T}, Discard a card: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Phase draft aaa1888bbd6f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueWitch
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
