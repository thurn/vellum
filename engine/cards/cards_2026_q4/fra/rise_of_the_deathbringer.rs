// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise of the Deathbringer {4}{B}
//! Instant
//!
//! Choose one —
//! • Draw cards equal to the greatest power among creatures you control. You lose life equal to the
//! number of cards drawn this way.
//! • All creatures get -3/-3 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiseOfTheDeathbringer
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                Effect::Draw {
                    player: you(),
                    count: Amount::Greatest(
                        Stat::Power,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                },
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::ThatMany,
                },
            ]),
            &[],
        ),
        Mode::new(
            &modify(
                permanents(Filter::Types(Types::CREATURE)),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();
