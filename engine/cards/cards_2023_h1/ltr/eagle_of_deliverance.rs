// Generated from the card store by `just card header`: notes go below the end marker.
//! Eagle of Deliverance {4}{W}{W}
//! Creature — Bird Soldier, 5/5
//!
//! Flying
//! When this creature enters, put an indestructible counter on another target creature you control.
//! Draw a card if that creature's power is 2 or less.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::EagleOfDeliverance
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&sequence(&[
            add_counters(target(), CounterKind::Indestructible, 1),
            if_then(
                Condition::Is(Objects::Target(SpecIx::new(0)), power_at_most(2)),
                &draw(you(), 1),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
