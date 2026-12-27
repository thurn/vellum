// Generated from the card store by `just card header`: notes go below the end marker.
//! Borrowed Hostility {R}
//! Instant
//!
//! Escalate {3} (Pay this cost for each mode chosen beyond the first.)
//! Choose one or both —
//! • Target creature gets +3/+0 until end of turn.
//! • Target creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorrowedHostility
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::range(1, 2),
            &[
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::ModifyPt(3, 0)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::creature()],
                ),
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::creature()],
                ),
            ],
        )
        .escalating(mana("{3}")),
    )])
    .card();
