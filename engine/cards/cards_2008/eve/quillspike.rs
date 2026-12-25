// Generated from the card store by `just card header`: notes go below the end marker.
//! Quillspike {2}{B/G}
//! Creature — Beast, 1/1
//!
//! {B/G}, Remove a -1/-1 counter from a creature you control: This creature gets +3/+3 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 8c3677b73710, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Quillspike
    .abilities(&[Ability::activated(Cost::of(
        mana("{B/G}"),
        &[CostPart::remove_counter_from(
            CounterKind::MinusOne,
            Filter::Types(Types::CREATURE),
        )],
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(3, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
