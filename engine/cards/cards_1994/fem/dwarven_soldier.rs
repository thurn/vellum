// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Soldier {1}{R}
//! Creature — Dwarf Soldier, 2/1
//!
//! Whenever this creature blocks or becomes blocked by one or more Orcs, this creature gets +0/+2
//! until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenSoldier
    .abilities(&[
        Ability::triggered(&Trigger::blocks_or_becomes_blocked_by_one_or_more_of(
            vellum_card::Subject::This,
            &Filter::Subtype(Subtype::Orc),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
