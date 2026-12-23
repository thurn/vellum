// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantatog {1}{W}{U}
//! Creature — Atog, 1/2
//!
//! Sacrifice an enchantment: This creature gets +1/+1 until end of turn.
//! Discard a card: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 4a6d51664e33: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Phantatog
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ENCHANTMENT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
