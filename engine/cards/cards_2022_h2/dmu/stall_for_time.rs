// Generated from the card store by `just card header`: notes go below the end marker.
//! Stall for Time {2}{W}
//! Instant
//!
//! Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
//! Tap up to two target creatures. If this spell was kicked, put a stun counter on each of those
//! creatures. (If a permanent with a stun counter would become untapped, remove one from it
//! instead.)
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StallForTime
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &add_counters(target(), CounterKind::Stun, 1),
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
