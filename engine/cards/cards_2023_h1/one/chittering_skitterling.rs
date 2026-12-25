// Generated from the card store by `just card header`: notes go below the end marker.
//! Chittering Skitterling {2}{B}
//! Creature — Phyrexian Rat, 1/4
//!
//! Corrupted — Sacrifice an artifact or creature: Draw a card. Activate only if an opponent has
//! three or more poison counters and only once each turn.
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

pub static CARD: CardDef = Printed::ChitteringSkitterling
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))]))
        .only_if(&CORRUPTED)
        .once_each_turn()
        .effect(&draw(you(), 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Corrupted")])
    .card();
