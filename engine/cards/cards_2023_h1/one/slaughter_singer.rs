// Generated from the card store by `just card header`: notes go below the end marker.
//! Slaughter Singer {G}{W}
//! Creature — Phyrexian Cleric, 2/2
//!
//! Toxic 2 (Players dealt combat damage by this creature also get two poison counters.)
//! Whenever another creature you control with toxic attacks, it gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::SlaughterSinger
    .abilities(&[
        Ability::toxic(2),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            Subject::Another(Filter::All(&[creature(), yours(), Filter::WithToxic])),
        ))
        .effect(&modify(
            that_card(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
