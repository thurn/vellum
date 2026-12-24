// Generated from the card store by `just card header`: notes go below the end marker.
//! Seeker's Folly {2}{B}
//! Sorcery
//!
//! Choose one —
//! • Target opponent discards two cards.
//! • Creatures your opponents control get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 298bc5027d69, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeekersFolly
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&discard(target_player(), 2), &[TargetSpec::opponent()]),
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();
