// Generated from the card store by `just card header`: notes go below the end marker.
//! Noxious Hatchling {3}{B/G}
//! Creature — Elemental, 6/6
//!
//! This creature enters with four -1/-1 counters on it.
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! Whenever you cast a black spell, remove a -1/-1 counter from this creature.
//! Whenever you cast a green spell, remove a -1/-1 counter from this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoxiousHatchling
    .keywords(Keywords::WITHER)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(4),
        )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLACK)))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::GREEN)))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
