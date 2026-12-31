// Generated from the card store by `just card header`: notes go below the end marker.
//! Warping Wurm {2}{G}{U}
//! Creature — Wurm, 1/1
//!
//! Phasing (This phases in or out before you untap during each of your untap steps. While it's
//! phased out, it's treated as though it doesn't exist.)
//! At the beginning of your upkeep, this creature phases out unless you pay {2}{G}{U}.
//! Whenever this creature phases in, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef =
    Printed::WarpingWurm
        .keywords(Keywords::PHASING)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&phase_out(this()), you(), mana("{2}{G}{U}"))),
            Ability::triggered(&Trigger::of(TriggerEvent::PhasesIn, Subject::This))
                .effect(&add_counters(Objects::This, CounterKind::PlusOne, 1)),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PACIFISM: &str = Card::Pacifism;
    const RIPPLE: &str = Card::RealityRipple;
    const ISLAND: &str = Card::Island;
    const PLAINS: &str = Card::Plains;
    const WURM: &str = Card::WarpingWurm;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it returns with the opponent's Aura on it, then phases out again")
                .interaction(&[PACIFISM, RIPPLE])
                .battlefield(P0, &[ISLAND, ISLAND, FOREST, FOREST])
                .battlefield(P1, &[PLAINS, PLAINS, ISLAND, ISLAND])
                .hand(P0, &[WURM])
                .hand(P1, &[PACIFISM, RIPPLE])
                .library(P0, &[ISLAND; 8])
                .library(P1, &[ISLAND; 8])
                .actions(&[
                    ME.casts(WURM),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(PACIFISM),
                    Resolve,
                    THEM.casts(RIPPLE),
                    THEM.targets(WURM),
                    Resolve,
                    ME.controls(WURM, 0),
                    THEM.controls(PACIFISM, 0),
                    THEM.plays(ISLAND),
                    ME.chooses(DecisionKind::TriggerOrder, WURM),
                    ME.controls(WURM, 1),
                    THEM.controls(PACIFISM, 1),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    advance_to(5, TurnStep::Upkeep),
                    ME.controls(WURM, 0),
                    THEM.controls(PACIFISM, 0),
                ]),
        ];
}
