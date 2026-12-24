// Generated from the card store by `just card header`: notes go below the end marker.
//! Facevaulter {B}
//! Creature — Goblin Warrior, 1/1
//!
//! {B}, Sacrifice a Goblin: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 6bccc3f4ea5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Facevaulter
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Goblin))],
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
