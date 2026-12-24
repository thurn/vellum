// Generated from the card store by `just card header`: notes go below the end marker.
//! Patchwork Automaton {2}
//! Artifact Creature — Construct, 1/1
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Whenever you cast an artifact spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread f2a4b1e9b563, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatchworkAutomaton
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
