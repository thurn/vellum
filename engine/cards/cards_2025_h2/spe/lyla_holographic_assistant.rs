// Generated from the card store by `just card header`: notes go below the end marker.
//! Lyla, Holographic Assistant {3}{U}
//! Legendary Artifact Creature — Illusion Advisor, 2/2
//!
//! Whenever you draw a card, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 160d93859ad1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LylaHolographicAssistant
    .abilities(
        &[Ability::triggered(&const { Trigger::draws(Players::You) })
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1))],
    )
    .card();
