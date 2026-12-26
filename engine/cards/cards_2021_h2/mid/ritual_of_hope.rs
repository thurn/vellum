// Generated from the card store by `just card header`: notes go below the end marker.
//! Ritual of Hope {1}{W}
//! Instant
//!
//! Creatures you control get +1/+1 until end of turn.
//! Coven — If you control three or more creatures with different powers, creatures you control get
//! +2/+1 until end of turn instead.
// End of the generated card header.
// Provisional (unread 395d0efdb5f7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitualOfHope
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Distinct(
                Quality::Power,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            ),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ),
        &modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        ),
        &modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
    ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Coven")])
    .card();
