// Generated from the card store by `just card header`: notes go below the end marker.
//! Flesh-Eater Imp {3}{B}
//! Creature — Phyrexian Imp, 2/2
//!
//! Flying
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! Sacrifice a creature: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 8deca394aced: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleshEaterImp
    .keywords(Keywords::FLYING.union(Keywords::INFECT))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
