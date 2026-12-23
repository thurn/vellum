// Generated from the card store by `just card header`: notes go below the end marker.
//! Maw of the Obzedat {3}{W}{B}
//! Creature — Thrull, 3/3
//!
//! Sacrifice a creature: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 93b21c07429d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MawOfTheObzedat
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
