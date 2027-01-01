// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Wave {2}{R}
//! Instant
//!
//! Seismic Wave deals 2 damage to any target and 1 damage to each nonartifact creature target
//! opponent controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SeismicWave
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::any_target(), TargetSpec::opponent()])
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::target(SpecIx::new(0)), Amount::Fixed(2)),
                (
                    Recipients::Permanents(permanents_controlled_by(
                        &nth_target_player(1),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Types(Types::ARTIFACT)),
                        ]),
                    )),
                    Amount::Fixed(1),
                ),
            ],
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAVE: &str = Card::SeismicWave;
    /// A 1/1 creature, and a 1/1 artifact creature.
    const ELVES: &str = Card::LlanowarElves;
    const MEMNITE: &str = Card::Memnite;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Seismic Wave spares artifact creatures and its caster's creatures")
                .interaction(&[ELVES, MEMNITE])
                .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain, ELVES])
                .battlefield(P1, &[ELVES, MEMNITE])
                .hand(P0, &[WAVE])
                .actions(&[
                    ME.casts(WAVE),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(18),
                    THEM.controls(ELVES, 0),
                    THEM.controls(MEMNITE, 1),
                    ME.controls(ELVES, 1),
                ]),
        ];
}
