// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ten Rings {8}
//! Legendary Artifact
//!
//! Your maximum hand size is ten.
//! At the beginning of your end step, if you have fewer than ten cards in hand, draw cards equal to
//! the difference.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The cards in your hand.
const HAND: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Hand,
    players: &Players::You,
    filter: Filter::Any,
});

pub static CARD: CardDef = Printed::TheTenRings
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MaximumHandSize(HandSize::Set(10)),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                HAND,
                Comparison::LessThan,
                Amount::Fixed(10),
            ))
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::Difference(&Amount::Fixed(10), &HAND),
            }),
    ])
    .card();
