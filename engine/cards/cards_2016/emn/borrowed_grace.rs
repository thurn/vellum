// Generated from the card store by `just card header`: notes go below the end marker.
//! Borrowed Grace {2}{W}
//! Instant
//!
//! Escalate {1}{W} (Pay this cost for each mode chosen beyond the first.)
//! Choose one or both —
//! • Creatures you control get +2/+0 until end of turn.
//! • Creatures you control get +0/+2 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorrowedGrace
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::range(1, 2),
            &[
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
            ],
        )
        .escalating(mana("{1}{W}")),
    )])
    .card();
