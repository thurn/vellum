// Generated from the card store by `just card header`: notes go below the end marker.
//! Ash, Party Crasher {R}{W}
//! Legendary Creature — Human Peasant, 2/2
//!
//! Haste
//! Celebration — Whenever Ash attacks, if two or more nonland permanents entered the battlefield
//! under your control this turn, put a +1/+1 counter on Ash.
// End of the generated card header.
// Provisional (unread ac41c6d7c762, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshPartyCrasher
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Tally(
                Players::You,
                Tally::EnteredMatching(&Filter::Not(&Filter::Types(Types::LAND))),
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .flavor_words(&[FlavorWord::new(0, "Celebration")])
    .card();
