// Generated from the card store by `just card header`: notes go below the end marker.
//! Gitaxian Raptor {2}{U}
//! Creature — Phyrexian Bird, 1/4
//!
//! Flying
//! This creature enters with three oil counters on it.
//! Remove an oil counter from this creature: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 486ce0fafb89, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GitaxianRaptor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Oil)])).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
