// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindwarper {2}{B}{B}
//! Creature — Spirit, 0/0
//!
//! This creature enters with three +1/+1 counters on it.
//! {2}{B}, Remove a +1/+1 counter from this creature: Target player discards a card. Activate only
//! as a sorcery.
// End of the generated card header.
// Provisional (unread 0354299047d7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mindwarper
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 1)),
    ])
    .card();
