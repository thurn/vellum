// Generated from the card store by `just card header`: notes go below the end marker.
//! Bag End Porter {3}{G}
//! Creature — Dwarf, 4/4
//!
//! Whenever this creature attacks, it gets +X/+X until end of turn, where X is the number of
//! legendary creatures you control.
// End of the generated card header.
// Phase draft ec608e66979f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BagEndPorter
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
