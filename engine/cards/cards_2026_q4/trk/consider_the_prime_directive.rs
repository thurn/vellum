// Generated from the card store by `just card header`: notes go below the end marker.
//! Consider the Prime Directive {2}{U}
//! Instant
//!
//! Choose one —
//! • Interfere — Counter target spell unless its controller pays {3}.
//! • Observe — Tap up to one target creature and put a stun counter on it. Draw a card. (If a
//! permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsiderThePrimeDirective
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &unless_its_controller_pays(&counter(target()), mana("{3}")),
            &[TargetSpec::spell()],
        )
        .costed(ManaCost::NONE, Some("Interfere")),
        Mode::new(
            &sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
                draw(you(), 1),
            ]),
            &[TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )],
        )
        .costed(ManaCost::NONE, Some("Observe")),
    ]))])
    .card();
