// Generated from the card store by `just card header`: notes go below the end marker.
//! Power of Persuasion {2}{U}
//! Sorcery
//!
//! Choose target creature an opponent controls, then roll a d20.
//! 1—9 | Return it to its owner's hand.
//! 10—19 | Its owner puts it on their choice of the top or bottom of their library.
//! 20 | Gain control of it until the end of your next turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerOfPersuasion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::roll_d(
            20,
            &[
                row(1, 9, &[return_to_hand(target())]),
                row(
                    10,
                    19,
                    &[put_into_library(target(), LibraryPosition::TopOrBottom)],
                ),
                row(
                    20,
                    20,
                    &[modify(
                        target(),
                        &[Modification::Control],
                        Duration::EndOfYourNextTurn,
                    )],
                ),
            ],
        ))])
    .card();
