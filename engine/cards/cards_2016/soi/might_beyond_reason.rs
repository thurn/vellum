// Generated from the card store by `just card header`: notes go below the end marker.
//! Might Beyond Reason {3}{G}
//! Instant
//!
//! Put two +1/+1 counters on target creature.
//! Delirium — Put three +1/+1 counters on that creature instead if there are four or more card
//! types among cards in your graveyard.
// End of the generated card header.
// Provisional (unread 68d39b527089, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightBeyondReason
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
            &add_counters(target(), CounterKind::PlusOne, 3),
            &add_counters(target(), CounterKind::PlusOne, 2),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::instead_last(0, "Delirium")])
    .card();
