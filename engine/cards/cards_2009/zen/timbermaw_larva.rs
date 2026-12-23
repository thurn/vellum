// Generated from the card store by `just card header`: notes go below the end marker.
//! Timbermaw Larva {3}{G}
//! Creature — Beast, 2/2
//!
//! Whenever this creature attacks, it gets +1/+1 until end of turn for each Forest you control.
// End of the generated card header.
// Phase draft 4643afff2708: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimbermawLarva
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Whose(&Players::You),
            ]))),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
