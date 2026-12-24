// Generated from the card store by `just card header`: notes go below the end marker.
//! Indulgent Aristocrat {B}
//! Creature — Vampire Noble, 1/1
//!
//! Lifelink
//! {2}, Sacrifice a creature: Put a +1/+1 counter on each Vampire you control.
// End of the generated card header.
// Provisional (unread a1ed509c789d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndulgentAristocrat
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Subtype(Subtype::Vampire),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
