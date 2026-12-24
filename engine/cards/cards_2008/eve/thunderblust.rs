// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderblust {2}{R}{R}{R}
//! Creature — Elemental, 7/2
//!
//! Haste
//! This creature has trample as long as it has a -1/-1 counter on it.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (unread ab6cc6c86dc6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thunderblust
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(
                Objects::This,
                with_counter(CounterKind::MinusOne),
            )),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::persist(),
    ])
    .card();
