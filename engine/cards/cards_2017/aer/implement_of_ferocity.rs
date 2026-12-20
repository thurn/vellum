// Generated from the card store by `just card header`: notes go below the end marker.
//! Implement of Ferocity {1}
//! Artifact
//!
//! {G}, Sacrifice this artifact: Put a +1/+1 counter on target creature. Activate only as a
//! sorcery.
//! When this artifact is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Phase draft 6970795c15f7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImplementOfFerocity
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
