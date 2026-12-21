// Generated from the card store by `just card header`: notes go below the end marker.
//! Selfless Cathar {W}
//! Creature — Human Cleric, 1/1
//!
//! {1}{W}, Sacrifice this creature: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft b9a2696dbdb9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelflessCathar
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
