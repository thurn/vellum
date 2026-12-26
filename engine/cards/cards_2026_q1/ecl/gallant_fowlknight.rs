// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallant Fowlknight {3}{W}
//! Creature — Kithkin Knight, 3/4
//!
//! When this creature enters, creatures you control get +1/+0 until end of turn. Kithkin creatures
//! you control also gain first strike until end of turn.
// End of the generated card header.
// Provisional (unread 6a74b5d48fee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GallantFowlknight
    .abilities(&[when_enters(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Kithkin),
            ])),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
