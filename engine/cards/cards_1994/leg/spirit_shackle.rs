// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit Shackle {B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature becomes tapped, put a -0/-2 counter on it.
// End of the generated card header.
// Provisional (unread 66dbc3e63300, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritShackle
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&add_counters(
                that_card(),
                CounterKind::MinusZeroMinusTwo,
                1,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
