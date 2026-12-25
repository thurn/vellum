// Generated from the card store by `just card header`: notes go below the end marker.
//! Kuldotha Cackler {2}{R}
//! Creature — Phyrexian Hyena, 2/3
//!
//! Trample
//! Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of
//! permanents you control with oil counters on them.
// End of the generated card header.
// Provisional (unread bdd51c3eb56b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KuldothaCackler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    with_counter(CounterKind::Oil),
                ]))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
