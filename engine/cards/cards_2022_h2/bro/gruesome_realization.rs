// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruesome Realization {1}{B}{B}
//! Sorcery
//!
//! Choose one —
//! • You draw two cards and you lose 2 life.
//! • Creatures your opponents control get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread c17ef883b45a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruesomeRealization
    .abilities(&[Ability::modal(&Modal::choose_one(&[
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
    ]))])
    .card();
