// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloryscale Viashino {1}{R}{G}{W}
//! Creature — Lizard Soldier, 3/3
//!
//! Whenever you cast a multicolored spell, this creature gets +3/+3 until end of turn.
// End of the generated card header.
// Phase draft 87da5b1b0eff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::GloryscaleViashino
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored)).effect(
                &modify(this(), &[Modification::ModifyPt(3, 3)], Duration::EndOfTurn),
            ),
        ])
        .card();
