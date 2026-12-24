// Generated from the card store by `just card header`: notes go below the end marker.
//! Brutalizer Exarch {5}{G}
//! Creature — Phyrexian Cleric, 3/3
//!
//! When this creature enters, choose one —
//! • Search your library for a creature card, reveal it, then shuffle and put that card on top.
//! • Put target noncreature permanent on the bottom of its owner's library.
// End of the generated card header.
// Provisional (unread 9d1f85225d26, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrutalizerExarch
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &search(
                    you(),
                    Filter::Types(Types::CREATURE),
                    Found::RevealOnTopAfterShuffle,
                ),
                &[],
            ),
            Mode::new(
                &put_into_library(target(), LibraryPosition::Bottom),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                )],
            ),
        ])),
    ])
    .card();
