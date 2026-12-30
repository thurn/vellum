// Generated from the card store by `just card header`: notes go below the end marker.
//! Aberrant Manawurm {3}{G}
//! Creature — Wurm, 2/5
//!
//! Trample
//! Whenever you cast an instant or sorcery spell, this creature gets +X/+0 until end of turn, where
//! X is the amount of mana spent to cast that spell.
// End of the generated card header.
// Provisional (unread 8aeb883860c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AberrantManawurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
