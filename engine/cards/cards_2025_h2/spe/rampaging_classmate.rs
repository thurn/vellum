// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Classmate {2}{R}
//! Creature — Lizard Berserker, 3/2
//!
//! Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking
//! creature.
// End of the generated card header.
// Provisional (unread f7118221d9e6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampagingClassmate
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])))),
            &Amount::Fixed(0),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
