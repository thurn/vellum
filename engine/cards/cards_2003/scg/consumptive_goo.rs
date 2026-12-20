// Generated from the card store by `just card header`: notes go below the end marker.
//! Consumptive Goo {B}{B}
//! Creature — Ooze, 1/1
//!
//! {2}{B}{B}: Target creature gets -1/-1 until end of turn. Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 028e158f9326: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsumptiveGoo
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}{B}")))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            add_counters(this(), CounterKind::PlusOne, 1),
        ]))])
    .card();
