// Generated from the card store by `just card header`: notes go below the end marker.
//! Book of Mazarbul {2}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't
//! control an Army, create a 0/0 black Orc Army creature token first.)
//! II — Amass Orcs 2.
//! III — Creatures you control get +1/+0 and gain menace until end of turn.
// End of the generated card header.
// Provisional (unread 333a2c904c88, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BookOfMazarbul
    .abilities(&[
        Ability::chapter(1).effect(&amass(crate::tokens::ORCS, 1)),
        Ability::chapter(2).effect(&amass(crate::tokens::ORCS, 2)),
        Ability::chapter(3).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
