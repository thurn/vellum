// Generated from the card store by `just card header`: notes go below the end marker.
//! Taniwha {3}{U}{U}
//! Legendary Creature — Serpent, 7/7
//!
//! Trample
//! Phasing (This phases in or out before you untap during each of your untap steps. While it's
//! phased out, it's treated as though it doesn't exist.)
//! At the beginning of your upkeep, all lands you control phase out. (They phase in before you
//! untap during your next untap step.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Taniwha
    .keywords(Keywords::PHASING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&phase_out(
            permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PACIFISM: &str = Card::Pacifism;
    const RIPPLE: &str = Card::RealityRipple;
    const ISLAND: &str = Card::Island;
    const PLAINS: &str = Card::Plains;
    const TANIWHA: &str = Card::Taniwha;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it returns with the opponent's Aura on it, then phases out again")
                .interaction(&[PACIFISM, RIPPLE])
                .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
                .battlefield(P1, &[PLAINS, PLAINS, ISLAND, ISLAND])
                .hand(P0, &[TANIWHA])
                .hand(P1, &[PACIFISM, RIPPLE])
                .library(P0, &[ISLAND; 8])
                .library(P1, &[ISLAND; 8])
                .actions(&[
                    ME.casts(TANIWHA),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(PACIFISM),
                    Resolve,
                    THEM.casts(RIPPLE),
                    THEM.targets(TANIWHA),
                    Resolve,
                    ME.controls(TANIWHA, 0),
                    THEM.controls(PACIFISM, 0),
                    advance_to(3, TurnStep::Upkeep),
                    ME.controls(TANIWHA, 1),
                    THEM.controls(PACIFISM, 1),
                    Resolve,
                    ME.controls(ISLAND, 0),
                    advance_to(5, TurnStep::Upkeep),
                    ME.controls(TANIWHA, 0),
                    THEM.controls(PACIFISM, 0),
                    ME.controls(ISLAND, 5),
                ]),
        ];
}
