// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodline Culling {1}{B}{B}
//! Instant
//!
//! Choose one —
//! • Target creature gets -5/-5 until end of turn.
//! • Creature tokens get -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 95117e956014, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodlineCulling
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(-5, -5)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Token,
                ])),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();
