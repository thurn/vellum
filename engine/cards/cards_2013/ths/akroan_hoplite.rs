// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroan Hoplite {R}{W}
//! Creature — Human Soldier, 1/2
//!
//! Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of
//! attacking creatures you control.
// End of the generated card header.
// Phase draft b027f778a33a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkroanHoplite
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Attacking,
                ]))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
