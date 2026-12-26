// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Animus {1}{G}
//! Instant
//!
//! Put a +1/+1 counter on target creature you control if it's legendary. Then it fights target
//! creature an opponent controls. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::AncientAnimus
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Permanent, Filter::All(&[creature(), yours()])),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            ),
        ])
        .effect(&sequence(&[
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ),
                &add_counters(target(), CounterKind::PlusOne, 1),
            ),
            fight(nth_target(0), nth_target(1)),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card();
