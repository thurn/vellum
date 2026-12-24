// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantatog {1}{W}{U}
//! Creature — Atog, 1/2
//!
//! Sacrifice an enchantment: This creature gets +1/+1 until end of turn.
//! Discard a card: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 4a6d51664e33, rulings, ui): `just set debt` says what is left to settle.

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
