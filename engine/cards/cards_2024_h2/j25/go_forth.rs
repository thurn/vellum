// Generated from the card store by `just card header`: notes go below the end marker.
//! Go Forth {G}
//! Instant
//!
//! Choose one —
//! • Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
//! • Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoForth
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
            &[],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();
