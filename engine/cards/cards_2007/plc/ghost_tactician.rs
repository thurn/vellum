// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost Tactician {4}{W}
//! Creature — Spirit Spellshaper, 2/5
//!
//! {W}, {T}, Discard a card: Creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 7296433c21a7, rulings, ui): `just set debt` says what is left to settle.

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
