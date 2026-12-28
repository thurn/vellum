// Generated from the card store by `just card header`: notes go below the end marker.
//! Set Phasers to . . . {W}
//! Instant
//!
//! Choose one —
//! • Stun — Tap target creature and put a stun counter on it. (If a permanent with a stun counter
//! would become untapped, remove one from it instead.)
//! • Kill — This spell deals 3 damage to target attacking creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SetPhasersTo
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ]),
            &[TargetSpec::creature()],
        )
        .costed(ManaCost::NONE, Some("Stun")),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))],
        )
        .costed(ManaCost::NONE, Some("Kill")),
    ]))])
    .card();
