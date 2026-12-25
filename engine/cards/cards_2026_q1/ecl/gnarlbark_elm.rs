// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnarlbark Elm {2}{B}
//! Creature — Treefolk Warlock, 3/4
//!
//! This creature enters with two -1/-1 counters on it.
//! {2}{B}, Remove two counters from this creature: Target creature gets -2/-2 until end of turn.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 4df779acc31c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnarlbarkElm
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::remove_any_n(2)]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
