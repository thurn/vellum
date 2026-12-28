// Generated from the card store by `just card header`: notes go below the end marker.
//! Subcommander T'Pol {2}{U}
//! Legendary Creature — Vulcan Scientist, 3/1
//!
//! Flash
//! When Subcommander T'Pol enters, choose one —
//! • Counter target activated or triggered ability.
//! • Tap up to one target artifact or creature. Put a stun counter on it. (If a permanent with a
//! stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SubcommanderTpol
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&counter(target()), &[TargetSpec::ability()]),
            Mode::new(
                &sequence(&[
                    Effect::Tap(target()),
                    add_counters(target(), CounterKind::Stun, 1),
                ]),
                &[TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                )],
            ),
        ])),
    ])
    .card();
