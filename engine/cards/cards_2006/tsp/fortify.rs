// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortify {2}{W}
//! Instant
//!
//! Choose one —
//! • Creatures you control get +2/+0 until end of turn.
//! • Creatures you control get +0/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 3bb91e138bdf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fortify
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(0, 2)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();
