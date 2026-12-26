// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Firecat {3}{R}{R}
//! Creature — Elemental Cat, 0/0
//!
//! Trample
//! This creature enters with seven +1/+1 counters on it.
//! Whenever you tap a land for mana, remove a +1/+1 counter from this creature.
// End of the generated card header.
// Provisional (unread b7f0f9f1a292, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageFirecat
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(7),
        )),
        Ability::triggered(&Trigger::tapped_for_mana(
            vellum_card::Subject::A(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            Players::You,
        ))
        .effect(&remove_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
