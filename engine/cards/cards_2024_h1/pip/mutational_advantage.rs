// Generated from the card store by `just card header`: notes go below the end marker.
//! Mutational Advantage {1}{G}{U}
//! Instant
//!
//! Permanents you control with counters on them gain hexproof and indestructible until end of turn.
//! Prevent all damage that would be dealt to those permanents this turn. Proliferate. (Choose any
//! number of permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MutationalAdvantage
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[yours(), with_any_counter()])),
            &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        ),
        // The permanents the first sentence acted on, whatever counters they gain or lose later.
        prevent_all_damage(Objects::Those),
        Effect::Proliferate,
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Permanent))])])
    .card();
