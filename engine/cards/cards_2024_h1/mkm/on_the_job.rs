// Generated from the card store by `just card header`: notes go below the end marker.
//! On the Job {2}{W}{W}
//! Instant
//!
//! Creatures you control get +2/+1 until end of turn. Investigate. (Create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread a6602a0f37de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::OnTheJob
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        ),
        investigate(),
    ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
