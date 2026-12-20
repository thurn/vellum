// Generated from the card store by `just card header`: notes go below the end marker.
//! Festival Crasher {1}{R}
//! Creature — Devil, 1/3
//!
//! Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft cbd52a4ccba5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::FestivalCrasher
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
            ),
        ])
        .card();
