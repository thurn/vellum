// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunger of the Howlpack {G}
//! Instant
//!
//! Put a +1/+1 counter on target creature.
//! Morbid — Put three +1/+1 counters on that creature instead if a creature died this turn.
// End of the generated card header.
// Provisional (unread 54d0404e03a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HungerOfTheHowlpack
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &add_counters(target(), CounterKind::PlusOne, 3),
            &add_counters(target(), CounterKind::PlusOne, 1),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::instead_last(0, "Morbid")])
    .card();
