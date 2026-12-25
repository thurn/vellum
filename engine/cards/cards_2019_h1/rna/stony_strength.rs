// Generated from the card store by `just card header`: notes go below the end marker.
//! Stony Strength {G}
//! Instant
//!
//! Put a +1/+1 counter on target creature you control. Untap that creature.
// End of the generated card header.
// Provisional (unread 8d2bf81a2ed3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StonyStrength
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            Effect::Untap(target()),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
