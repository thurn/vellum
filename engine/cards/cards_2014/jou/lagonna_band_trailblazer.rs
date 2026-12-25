// Generated from the card store by `just card header`: notes go below the end marker.
//! Lagonna-Band Trailblazer {W}
//! Creature — Centaur Scout, 0/4
//!
//! Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 65325b5f0515, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LagonnaBandTrailblazer
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
