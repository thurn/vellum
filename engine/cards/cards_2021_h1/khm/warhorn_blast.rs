// Generated from the card store by `just card header`: notes go below the end marker.
//! Warhorn Blast {4}{W}
//! Instant
//!
//! Creatures you control get +2/+1 until end of turn.
//! Foretell {2}{W} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Phase draft 400b8473dc67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarhornBlast
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        )),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{2}{W}"))])
    .card();
