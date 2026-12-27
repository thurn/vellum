// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctified Charge {4}{W}
//! Instant
//!
//! Creatures you control get +2/+1 until end of turn. White creatures you control also gain first
//! strike until end of turn. (They deal combat damage before creatures without first strike.)
// End of the generated card header.
// Provisional (unread 726371980c86, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctifiedCharge
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::WHITE),
            ])),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
