// Generated from the card store by `just card header`: notes go below the end marker.
//! Agrus Kos, Wojek Veteran {3}{R}{W}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Whenever Agrus Kos attacks, attacking red creatures get +2/+0 and attacking white creatures get
//! +0/+2 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgrusKosWojekVeteran
    .abilities(&[whenever_attacks(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Colors(Colors::RED),
            ])),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Colors(Colors::WHITE),
            ])),
            &[Modification::ModifyPt(0, 2)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
