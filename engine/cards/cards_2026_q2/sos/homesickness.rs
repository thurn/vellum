// Generated from the card store by `just card header`: notes go below the end marker.
//! Homesickness {4}{U}{U}
//! Instant
//!
//! Target player draws two cards. Tap up to two target creatures. Put a stun counter on each of
//! them. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (unread 6f85ce5dfbf0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Homesickness
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE)),
        ])
        .effect(&sequence(&[
            draw(target_player(), 2),
            Effect::Tap(nth_target(1)),
            add_counters(nth_target(1), CounterKind::Stun, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Stop])])
    .card();
