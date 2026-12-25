// Generated from the card store by `just card header`: notes go below the end marker.
//! Glistening Deluge {1}{B}{B}
//! Sorcery
//!
//! All creatures get -1/-1 until end of turn. Creatures that are green and/or white get an
//! additional -2/-2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlisteningDeluge
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN.union(Colors::WHITE)),
            ])),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
