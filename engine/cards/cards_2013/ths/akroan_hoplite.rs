// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroan Hoplite {R}{W}
//! Creature — Human Soldier, 1/2
//!
//! Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of
//! attacking creatures you control.
// End of the generated card header.
// Provisional (unread b027f778a33a, rulings, ui): `just set debt` says what is left to settle.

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
