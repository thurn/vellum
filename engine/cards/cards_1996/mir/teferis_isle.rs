// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Isle
//! Legendary Land
//!
//! Phasing (This phases in or out before you untap during each of your untap steps. While it's
//! phased out, it's treated as though it doesn't exist.)
//! Teferi's Isle enters tapped.
//! {T}: Add {U}{U}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisIsle
    .keywords(Keywords::PHASING)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Blue, 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RIPPLE: &str = Card::RealityRipple;
    const ISLAND: &str = Card::Island;
    const PLAINS: &str = Card::Plains;
    const ISLE: &str = Card::TeferisIsle;
    const GROWTH: &str = Card::WildGrowth;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it returns with the opponent's Aura on it, then phases out again")
                .interaction(&[GROWTH, RIPPLE])
                .battlefield(P0, &[])
                .battlefield(P1, &[FOREST, PLAINS, ISLAND, ISLAND])
                .hand(P0, &[ISLE])
                .hand(P1, &[GROWTH, RIPPLE])
                .library(P0, &[ISLAND; 8])
                .library(P1, &[ISLAND; 8])
                .actions(&[
                    ME.plays(ISLE),
                    ME.tapped(ISLE, 1),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(GROWTH),
                    THEM.targets(ISLE),
                    Resolve,
                    THEM.casts(RIPPLE),
                    THEM.targets(ISLE),
                    Resolve,
                    ME.controls(ISLE, 0),
                    THEM.controls(GROWTH, 0),
                    advance_to(3, TurnStep::Upkeep),
                    ME.controls(ISLE, 1),
                    THEM.controls(GROWTH, 1),
                    ME.tapped(ISLE, 0),
                    advance_to(5, TurnStep::Upkeep),
                    ME.controls(ISLE, 0),
                    THEM.controls(GROWTH, 0),
                ]),
        ];
}
