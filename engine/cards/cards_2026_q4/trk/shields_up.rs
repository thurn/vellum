// Generated from the card store by `just card header`: notes go below the end marker.
//! Shields Up! {1}{W}
//! Instant
//!
//! Target artifact or creature you control gains hexproof and indestructible until end of turn. If
//! it's a creature, put a +1/+1 counter on it. (It can't be the target of spells or abilities your
//! opponents control. Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldsUp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    target(),
                    Filter::Types(Types::CREATURE),
                ),
                &add_counters(target(), CounterKind::PlusOne, 1),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
