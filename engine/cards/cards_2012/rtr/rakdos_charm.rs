// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Charm {B}{R}
//! Instant
//!
//! Choose one —
//! • Exile target player's graveyard.
//! • Destroy target artifact.
//! • Each creature deals 1 damage to its controller.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosCharm
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(1),
        &[
            Mode::new(
                &exile(graveyard_of(&target_player())),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &for_each_object(
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                    },
                    &damage_from(
                        Objects::Each,
                        &Recipients::Players(Players::ControllerOf(Objects::Each)),
                        Amount::Fixed(1),
                    ),
                ),
                &[],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
