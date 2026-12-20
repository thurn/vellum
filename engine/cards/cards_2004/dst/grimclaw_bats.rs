// Generated from the card store by `just card header`: notes go below the end marker.
//! Grimclaw Bats {1}{B}
//! Creature — Bat, 1/1
//!
//! Flying
//! {B}, Pay 1 life: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 95c45328b306: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimclawBats
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::Life(1)])).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
