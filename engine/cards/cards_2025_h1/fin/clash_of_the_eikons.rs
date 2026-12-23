// Generated from the card store by `just card header`: notes go below the end marker.
//! Clash of the Eikons {G}
//! Sorcery
//!
//! Choose one or more —
//! • Target creature you control fights target creature an opponent controls.
//! • Remove a lore counter from target Saga you control. (Removing lore counters doesn't cause
//! chapter abilities to trigger.)
//! • Put a lore counter on target Saga you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClashOfTheEikons
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 3),
        &[
            Mode::new(
                &fight(target(), nth_target(1)),
                &[
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    ),
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::EachOpponent),
                        ]),
                    ),
                ],
            ),
            Mode::new(
                &remove_counters(target(), CounterKind::Lore, 1),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Subtype(Subtype::Saga), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(
                &add_counters(target(), CounterKind::Lore, 1),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Subtype(Subtype::Saga), Filter::Whose(&Players::You)]),
                )],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
