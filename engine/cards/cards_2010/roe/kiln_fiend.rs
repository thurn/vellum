// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiln Fiend {1}{R}
//! Creature — Elemental Beast, 1/2
//!
//! Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 8c653f306f92, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::KilnFiend
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(3, 0)], Duration::EndOfTurn),
            ),
        ])
        .card();
