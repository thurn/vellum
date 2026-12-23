// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Avalanchers {R}
//! Creature — Goblin Warrior, 1/1
//!
//! Sacrifice a land: This creature gets +2/+0 until end of turn. Activate only once each turn.
// End of the generated card header.
// Phase draft f6fd5a45888e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkkiAvalanchers
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
