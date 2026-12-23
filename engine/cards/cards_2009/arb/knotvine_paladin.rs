// Generated from the card store by `just card header`: notes go below the end marker.
//! Knotvine Paladin {G}{W}
//! Creature — Human Knight, 2/2
//!
//! Whenever this creature attacks, it gets +1/+1 until end of turn for each untapped creature you
//! control.
// End of the generated card header.
// Phase draft f4617d783b85: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnotvinePaladin
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Tapped),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Tapped),
            ]))),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
