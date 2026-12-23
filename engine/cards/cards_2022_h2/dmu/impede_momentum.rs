// Generated from the card store by `just card header`: notes go below the end marker.
//! Impede Momentum {1}{U}
//! Sorcery
//!
//! Tap target creature and put three stun counters on it. (If a permanent with a stun counter would
//! become untapped, remove one from it instead.)
//! Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Phase draft e05d8ebca3d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpedeMomentum
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 3),
            scry(you(), 1),
        ]))])
    .card();
