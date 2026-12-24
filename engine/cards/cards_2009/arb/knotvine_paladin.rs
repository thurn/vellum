// Generated from the card store by `just card header`: notes go below the end marker.
//! Knotvine Paladin {G}{W}
//! Creature — Human Knight, 2/2
//!
//! Whenever this creature attacks, it gets +1/+1 until end of turn for each untapped creature you
//! control.
// End of the generated card header.
// Provisional (unread f4617d783b85, rulings, ui): `just set debt` says what is left to settle.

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
