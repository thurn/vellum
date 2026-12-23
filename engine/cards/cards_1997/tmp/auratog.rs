// Generated from the card store by `just card header`: notes go below the end marker.
//! Auratog {1}{W}
//! Creature — Atog, 1/2
//!
//! Sacrifice an enchantment: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft ae8e922e5262: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Auratog
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ENCHANTMENT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
