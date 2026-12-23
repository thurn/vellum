// Generated from the card store by `just card header`: notes go below the end marker.
//! Mechanozoa {4}{U}{U}
//! Artifact Creature — Robot Jellyfish, 5/5
//!
//! When this creature enters, tap target artifact or creature an opponent controls and put a stun
//! counter on it. (If a permanent with a stun counter would become untapped, remove one from it
//! instead.)
//! Warp {2}{U} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mechanozoa
    .abilities(&[when_enters(&sequence(&[
        Effect::Tap(target()),
        add_counters(target(), CounterKind::Stun, 1),
    ]))
    .target(&TargetSpec::permanent(Filter::All(&[
        Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        Filter::Whose(&Players::EachOpponent),
    ])))])
    .casting(&[CastingOption::warp(mana("{2}{U}"))])
    .card();
