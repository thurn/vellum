// Generated from the card store by `just card header`: notes go below the end marker.
//! Adaptive Sporesinger {2}{G}
//! Creature — Phyrexian Druid, 2/2
//!
//! Vigilance
//! When this creature enters, choose one —
//! • Target creature gets +2/+2 and gains vigilance until end of turn.
//! • Proliferate. (Choose any number of permanents and/or players, then give each another counter
//! of each kind already there.)
// End of the generated card header.
// Provisional (unread 2a86eb337f2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdaptiveSporesinger
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 2),
                        Modification::AddKeywords(Keywords::VIGILANCE),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(&Effect::Proliferate, &[]),
        ])),
    ])
    .card();
