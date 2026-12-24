// Generated from the card store by `just card header`: notes go below the end marker.
//! Pursue Glory {3}{R}
//! Instant
//!
//! Attacking creatures get +2/+0 until end of turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 607830c4fa31, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PursueGlory
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
