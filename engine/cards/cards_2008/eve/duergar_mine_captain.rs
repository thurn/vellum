// Generated from the card store by `just card header`: notes go below the end marker.
//! Duergar Mine-Captain {2}{R/W}
//! Creature — Dwarf Soldier, 2/1
//!
//! {1}{R/W}, {Q}: Attacking creatures get +1/+0 until end of turn. ({Q} is the untap symbol.)
// End of the generated card header.
// Provisional (unread 4bde547c0029, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuergarMineCaptain
    .abilities(&[
        Ability::activated(Cost::of(mana("{R/W}{1}"), &[CostPart::UNTAP])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
