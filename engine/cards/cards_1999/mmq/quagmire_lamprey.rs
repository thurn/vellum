// Generated from the card store by `just card header`: notes go below the end marker.
//! Quagmire Lamprey {2}{B}
//! Creature — Fish, 1/1
//!
//! Whenever this creature becomes blocked by a creature, put a -1/-1 counter on that creature.
// End of the generated card header.
// Provisional (unread 540eb0c06979, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuagmireLamprey
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&add_counters(that_card(), CounterKind::MinusOne, 1))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
