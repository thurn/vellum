// Generated from the card store by `just card header`: notes go below the end marker.
//! Janjeet Sentry {2}{U}
//! Creature — Vedalken Soldier, 2/3
//!
//! When this creature enters, you get {E}{E} (two energy counters).
//! {T}, Pay {E}{E}: You may tap or untap target artifact or creature.
// End of the generated card header.
// Provisional (unread 6e9c421bf6cd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JanjeetSentry
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 2),
        ]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&may(
            you(),
            &if_else(
                Condition::Is(target(), Filter::Tapped),
                &Effect::Untap(target()),
                &Effect::Tap(target()),
            ),
        )),
    ])
    .card();
