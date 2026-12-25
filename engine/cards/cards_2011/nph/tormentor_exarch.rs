// Generated from the card store by `just card header`: notes go below the end marker.
//! Tormentor Exarch {3}{R}
//! Creature — Phyrexian Cleric, 2/2
//!
//! When this creature enters, choose one —
//! • Target creature gets +2/+0 until end of turn.
//! • Target creature gets -0/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 00146d449c25, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TormentorExarch
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(0, -2)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
        ])),
    ])
    .card();
