// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindwarper {2}{B}{B}
//! Creature — Spirit, 0/0
//!
//! This creature enters with three +1/+1 counters on it.
//! {2}{B}, Remove a +1/+1 counter from this creature: Target player discards a card. Activate only
//! as a sorcery.
// End of the generated card header.
// Phase draft 0354299047d7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
