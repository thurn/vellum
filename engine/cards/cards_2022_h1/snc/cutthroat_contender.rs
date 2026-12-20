// Generated from the card store by `just card header`: notes go below the end marker.
//! Cutthroat Contender {B}
//! Creature — Vampire Warrior, 1/1
//!
//! Pay 1 life: This creature gets +1/+0 until end of turn. Activate only once each turn.
// End of the generated card header.
// Phase draft 4af567c40168: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CutthroatContender
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Life(1)]))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
