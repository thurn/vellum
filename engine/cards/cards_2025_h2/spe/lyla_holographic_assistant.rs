// Generated from the card store by `just card header`: notes go below the end marker.
//! Lyla, Holographic Assistant {3}{U}
//! Legendary Artifact Creature — Illusion Advisor, 2/2
//!
//! Whenever you draw a card, put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft 160d93859ad1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LylaHolographicAssistant
    .abilities(
        &[Ability::triggered(&const { Trigger::draws(Players::You) })
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1))],
    )
    .card();
