// Generated from the card store by `just card header`: notes go below the end marker.
//! Bumi Bash {3}{R}
//! Sorcery
//!
//! Choose one —
//! • Bumi Bash deals damage equal to the number of lands you control to target creature.
//! • Destroy target land creature or nonbasic land.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BumiBash
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Count(&permanents(Filter::All(&[land(), yours()]))),
                },
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::AnyOf(&[
                    Filter::All(&[land(), creature()]),
                    nonbasic_land(),
                ]))],
            ),
        ],
        spree: false,
    })])
    .card();
