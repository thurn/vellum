// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromoka's Command {G}{W}
//! Instant
//!
//! Choose two —
//! • Prevent all damage target instant or sorcery spell would deal this turn.
//! • Target player sacrifices an enchantment of their choice.
//! • Put a +1/+1 counter on target creature.
//! • Target creature you control fights target creature you don't control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DromokasCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &prevent_damage(
                    Recipients::Permanents(target()),
                    Prevention::All,
                    None,
                    PreventSide::By,
                    false,
                ),
                &[TargetSpec::one(
                    TargetKind::Spell,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                )],
            ),
            Mode::new(
                &sacrifice_chosen(target_player(), Filter::Types(Types::ENCHANTMENT), 1),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 1),
                &[TargetSpec::creature()],
            ),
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
                            Filter::Not(&Filter::Whose(&Players::You)),
                        ]),
                    ),
                ],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
