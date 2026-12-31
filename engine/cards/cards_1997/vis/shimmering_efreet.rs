// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmering Efreet {2}{U}
//! Creature — Efreet, 2/2
//!
//! Flying
//! Phasing (This phases in or out before you untap during each of your untap steps. While it's
//! phased out, it's treated as though it doesn't exist.)
//! Whenever this creature phases in, target creature phases out. (It phases in before its
//! controller untaps during their next untap step.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::ShimmeringEfreet
    .keywords(Keywords::FLYING.union(Keywords::PHASING))
    .abilities(&[
        Ability::triggered(&Trigger::of(TriggerEvent::PhasesIn, Subject::This))
            .target(&TargetSpec::creature())
            .effect(&phase_out(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PACIFISM: &str = Card::Pacifism;
    const RIPPLE: &str = Card::RealityRipple;
    const ISLAND: &str = Card::Island;
    const PLAINS: &str = Card::Plains;
    const WALL: &str = Card::WallOfWood;
    const EFREET: &str = Card::ShimmeringEfreet;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it returns with the opponent's Aura on it, then phases out again")
                .interaction(&[PACIFISM, RIPPLE])
                .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
                .battlefield(P1, &[PLAINS, PLAINS, ISLAND, ISLAND, WALL])
                .hand(P0, &[EFREET])
                .hand(P1, &[PACIFISM, RIPPLE])
                .library(P0, &[ISLAND; 8])
                .library(P1, &[ISLAND; 8])
                .actions(&[
                    ME.casts(EFREET),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(PACIFISM),
                    THEM.targets(EFREET),
                    Resolve,
                    THEM.casts(RIPPLE),
                    THEM.targets(EFREET),
                    Resolve,
                    ME.controls(EFREET, 0),
                    THEM.controls(PACIFISM, 0),
                    THEM.plays(ISLAND),
                    ME.targets(WALL),
                    Resolve,
                    THEM.controls(WALL, 0),
                    ME.controls(EFREET, 1),
                    THEM.controls(PACIFISM, 1),
                    advance_to(5, TurnStep::Upkeep),
                    ME.controls(EFREET, 0),
                    THEM.controls(PACIFISM, 0),
                ]),
        ];
}
