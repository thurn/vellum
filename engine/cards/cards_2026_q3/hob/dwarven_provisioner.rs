// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Provisioner {1}{W}
//! Creature — Dwarf Citizen, 2/2
//!
//! {3}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft b5a45ee5efac: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
