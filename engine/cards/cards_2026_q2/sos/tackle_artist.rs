// Generated from the card store by `just card header`: notes go below the end marker.
//! Tackle Artist {3}{R}
//! Creature — Orc Sorcerer, 4/3
//!
//! Trample
//! Opus — Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature. If
//! five or more mana was spent to cast that spell, put two +1/+1 counters on this creature instead.
// End of the generated card header.
// Provisional (unread 8ae77691816a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TackleArtist
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&if_else(
            Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ),
            &add_counters(this(), CounterKind::PlusOne, 2),
            &add_counters(this(), CounterKind::PlusOne, 1),
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Opus")])
    .card();
