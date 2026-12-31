// Generated from the card store by `just card header`: notes go below the end marker.
//! Robo-Piñata {2}{W}
//! Artifact Creature — Clown Robot, 2/1
//!
//! When Robo-Piñata dies, choose one —
//! • You get {TK}{TK}.
//! • You may put a sticker on a nonland permanent you own.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoboPinata
    .abilities(&[
        Ability::triggered(&Trigger::DIES).choosing(&Modal::choose_one(&[
            Mode::new(&add_player_counters(you(), CounterKind::Ticket, 2), &[]),
            Mode::new(&may_put_sticker(nonland_permanent_you_own()), &[]),
        ])),
    ])
    .card();
