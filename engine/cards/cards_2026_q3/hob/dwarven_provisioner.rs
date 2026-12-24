// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Provisioner {1}{W}
//! Creature — Dwarf Citizen, 2/2
//!
//! {3}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread b5a45ee5efac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenProvisioner
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
