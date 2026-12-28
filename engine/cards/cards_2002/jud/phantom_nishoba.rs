// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantom Nishoba {5}{G}{W}
//! Creature — Cat Beast Spirit, 0/0
//!
//! Trample
//! This creature enters with seven +1/+1 counters on it.
//! Whenever this creature deals damage, you gain that much life.
//! If damage would be dealt to this creature, prevent that damage. Remove a +1/+1 counter from this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject};

pub static CARD: CardDef = Printed::PhantomNishoba
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(7),
        )),
        Ability::triggered(&Trigger::deals_in_all(Subject::This, Dealing::Any)).effect(
            &Effect::GainLife {
                player: you(),
                amount: Amount::Carried,
            },
        ),
        Ability::replacing(&Replacement::prevents_damage_always_remove_one_counter(
            CounterKind::PlusOne,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
