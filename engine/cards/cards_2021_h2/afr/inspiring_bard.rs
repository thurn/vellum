// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiring Bard {3}{G}
//! Creature — Elf Bard, 3/3
//!
//! When this creature enters, choose one —
//! • Bardic Inspiration — Target creature gets +2/+2 until end of turn.
//! • Song of Rest — You gain 3 life.
// End of the generated card header.
// Provisional (unread e747e4266905, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiringBard
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            )
            .costed(ManaCost::NONE, Some("Bardic Inspiration")),
            Mode::new(&gain_life(you(), 3), &[]).costed(ManaCost::NONE, Some("Song of Rest")),
        ])),
    ])
    .card();
