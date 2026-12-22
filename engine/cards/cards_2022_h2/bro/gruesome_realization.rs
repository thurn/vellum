// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruesome Realization {1}{B}{B}
//! Sorcery
//!
//! Choose one —
//! • You draw two cards and you lose 2 life.
//! • Creatures your opponents control get -1/-1 until end of turn.
// End of the generated card header.
// Phase draft c8c167aaf760: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruesomeRealization
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(&sequence(&[draw(you(), 2), lose_life(you(), 2)]), &[]),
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
