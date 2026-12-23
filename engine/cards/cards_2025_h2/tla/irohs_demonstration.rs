// Generated from the card store by `just card header`: notes go below the end marker.
//! Iroh's Demonstration {1}{R}
//! Sorcery — Lesson
//!
//! Choose one —
//! • Iroh's Demonstration deals 1 damage to each creature your opponents control.
//! • Iroh's Demonstration deals 4 damage to target creature.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrohsDemonstration
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(permanents(Filter::All(&[
                        creature(),
                        Filter::Whose(&Players::EachOpponent),
                    ]))),
                    amount: Amount::Fixed(1),
                },
                &[],
            ),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(4),
                },
                &[TargetSpec::creature()],
            ),
        ],
        spree: false,
    })])
    .card();
