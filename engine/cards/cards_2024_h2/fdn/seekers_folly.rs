// Generated from the card store by `just card header`: notes go below the end marker.
//! Seeker's Folly {2}{B}
//! Sorcery
//!
//! Choose one —
//! • Target opponent discards two cards.
//! • Creatures your opponents control get -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 18d45a170f28: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeekersFolly
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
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
        ],
        spree: false,
    })])
    .card();
