// Generated from the card store by `just card header`: notes go below the end marker.
//! Festival Crasher {1}{R}
//! Creature — Devil, 1/3
//!
//! Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread cbd52a4ccba5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::FestivalCrasher
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
            ),
        ])
        .card();
