// Generated from the card store by `just card header`: notes go below the end marker.
//! Borrowed Malevolence {B}
//! Instant
//!
//! Escalate {2} (Pay this cost for each mode chosen beyond the first.)
//! Choose one or both —
//! • Target creature gets +1/+1 until end of turn.
//! • Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorrowedMalevolence
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::range(1, 2),
            &[
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::ModifyPt(1, 1)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::creature()],
                ),
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::ModifyPt(-1, -1)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::creature()],
                ),
            ],
        )
        .escalating(mana("{2}")),
    )])
    .card();
