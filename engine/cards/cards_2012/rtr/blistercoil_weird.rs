// Generated from the card store by `just card header`: notes go below the end marker.
//! Blistercoil Weird {U/R}
//! Creature — Weird, 1/1
//!
//! Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn. Untap
//! it.
// End of the generated card header.
// Provisional (unread 2944f2598e54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlistercoilWeird
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
                Effect::Untap(this()),
            ],
        )),
    ])
    .card();
