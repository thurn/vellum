// Generated from the card store by `just card header`: notes go below the end marker.
//! Remedy {1}{W}
//! Instant
//!
//! Prevent the next 5 damage that would be dealt this turn to any number of targets, divided as you
//! choose.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::Remedy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(0, 5))
        .effect(&prevent_next_damage_divided(&Amount::Divided {
            spec: SpecIx::new(0),
            total: DividedTotal::Fixed(5),
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REMEDY: &str = Card::Remedy;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Remedy's shield is used up across two damage events")
                .at(1, P0, TurnStep::PrecombatMain)
                .interaction(&[Card::LightningBolt])
                .hand(P0, &[REMEDY, BOLT, BOLT])
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .actions(&[
                    ME.casts(REMEDY),
                    ME.target_count(1),
                    ME.targets_player(ME),
                    Resolve,
                    ME.casts(BOLT),
                    ME.targets_player(ME),
                    Resolve,
                    ME.life(20),
                    ME.casts(BOLT),
                    ME.targets_player(ME),
                    Resolve,
                    ME.life(19),
                ]),
        ];
}
