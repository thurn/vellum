// Generated from the card store by `just card header`: notes go below the end marker.
//! Federation Probe {U}
//! Artifact Creature — Construct, 1/1
//!
//! Flying
//! When this creature enters, choose one —
//! • Target creature gets +1/+1 until end of turn.
//! • Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 99bb9ad33f5d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FederationProbe
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(&surveil(you(), 1), &[]),
        ])),
    ])
    .card();
