// Generated from the card store by `just card header`: notes go below the end marker.
//! Rapier Wit {1}{W}
//! Instant
//!
//! Tap target creature. If it's your turn, put a stun counter on it. (If a permanent with a stun
//! counter would become untapped, remove one from it instead.)
//! Draw a card.
// End of the generated card header.
// Provisional (unread 1e7acfcca624, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RapierWit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            if_then(
                Condition::TurnOf(Players::You),
                &add_counters(target(), CounterKind::Stun, 1),
            ),
            draw(you(), 1),
        ]))])
    .card();
