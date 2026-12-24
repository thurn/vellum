// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubblebelt Rioters {1}{R}{G}
//! Creature — Human Berserker, 0/4
//!
//! Haste
//! Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest power
//! among creatures you control.
// End of the generated card header.
// Phase draft c0d2a5111347: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubblebeltRioters
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Greatest(
                    Stat::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
