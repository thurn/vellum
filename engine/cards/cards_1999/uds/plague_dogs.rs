// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Dogs {4}{B}
//! Creature — Phyrexian Zombie Dog, 3/3
//!
//! When this creature dies, all creatures get -1/-1 until end of turn.
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Provisional (unread 7543c1a3b44a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueDogs
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
