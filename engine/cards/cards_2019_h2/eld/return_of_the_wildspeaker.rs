// Generated from the card store by `just card header`: notes go below the end marker.
//! Return of the Wildspeaker {4}{G}
//! Instant
//!
//! Choose one —
//! • Draw cards equal to the greatest power among non-Human creatures you control.
//! • Non-Human creatures you control get +3/+3 until end of turn.
// End of the generated card header.
// Provisional (unread 2a37be2a81fd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReturnOfTheWildspeaker
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Draw {
                player: you(),
                count: Amount::Greatest(
                    Stat::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Subtype(Subtype::Human)),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            },
            &[],
        ),
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Human)),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();
