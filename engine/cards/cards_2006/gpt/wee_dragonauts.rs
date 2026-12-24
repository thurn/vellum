// Generated from the card store by `just card header`: notes go below the end marker.
//! Wee Dragonauts {1}{U}{R}
//! Creature — Faerie Wizard, 1/3
//!
//! Flying
//! Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 22a6c9067e96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::WeeDragonauts
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
            ),
        ])
        .card();
