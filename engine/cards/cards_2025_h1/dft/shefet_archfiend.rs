// Generated from the card store by `just card header`: notes go below the end marker.
//! Shefet Archfiend {5}{B}{B}
//! Creature — Demon, 5/5
//!
//! Flying
//! When this creature enters, all other creatures get -2/-2 until end of turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShefetArchfiend
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&modify(
            Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
