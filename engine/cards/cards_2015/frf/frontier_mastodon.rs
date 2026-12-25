// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontier Mastodon {2}{G}
//! Creature — Elephant, 3/2
//!
//! Ferocious — This creature enters with a +1/+1 counter on it if you control a creature with power
//! 4 or greater.
// End of the generated card header.
// Provisional (unread ec3053c7b706, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrontierMastodon
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::InZone(Zone::Battlefield),
            power_at_least(4),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Ferocious")])
    .card();
