// Generated from the card store by `just card header`: notes go below the end marker.
//! Freeze in Place {1}{U}
//! Sorcery
//!
//! Tap target creature an opponent controls and put three stun counters on it. Scry 2. (If a
//! permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Phase draft 7f23e555be7b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreezeInPlace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 3),
            scry(you(), 2),
        ]))])
    .card();
