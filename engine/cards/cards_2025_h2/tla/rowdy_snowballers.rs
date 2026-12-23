// Generated from the card store by `just card header`: notes go below the end marker.
//! Rowdy Snowballers {2}{U}
//! Creature — Human Peasant Ally, 2/2
//!
//! When this creature enters, tap target creature an opponent controls and put a stun counter on
//! it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RowdySnowballers
    .abilities(&[when_enters(&sequence(&[
        Effect::Tap(target()),
        add_counters(target(), CounterKind::Stun, 1),
    ]))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
    ))])
    .card();
