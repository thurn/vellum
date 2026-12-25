// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Necrotitan {2}{B}{B}
//! Creature — Phyrexian Horror, 6/6
//!
//! Corrupted — When this creature enters, sacrifice a creature unless an opponent has three or more
//! poison counters.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent has three or more poison counters."
const CORRUPTED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::PlayerCounters(Players::You, CounterKind::Poison),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::RavenousNecrotitan
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&if_then(
        Condition::Not(&CORRUPTED),
        &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Corrupted")])
    .card();
