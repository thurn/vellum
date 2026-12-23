// Generated from the card store by `just card header`: notes go below the end marker.
//! Lady Octopus, Inspired Inventor {U}
//! Legendary Creature — Human Scientist Villain, 0/2
//!
//! Whenever you draw your first or second card each turn, put an ingenuity counter on Lady Octopus.
//! {T}: You may cast an artifact spell from your hand with mana value less than or equal to the
//! number of ingenuity counters on Lady Octopus without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The artifact cards in your hand that the ingenuity counters are enough for.
const CHEAP_ARTIFACTS: Objects = Objects::InZoneOf {
    zone: Zone::Hand,
    players: &Players::You,
    filter: Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::stat(
            Stat::ManaValue,
            Comparison::AtMost,
            StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Ingenuity)),
        ),
    ]),
};

pub static CARD: CardDef = Printed::LadyOctopusInspiredInventor
    .abilities(&[
        Ability::triggered(&Trigger::draws_first_to(Players::You, 2)).effect(&add_counters(
            this(),
            CounterKind::Ingenuity,
            1,
        )),
        Ability::activated(Cost::TAP).effect(&may_cast_free(you(), CHEAP_ARTIFACTS)),
    ])
    .card();
