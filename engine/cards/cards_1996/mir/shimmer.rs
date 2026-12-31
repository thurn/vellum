// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmer {2}{U}{U}
//! Enchantment
//!
//! As this enchantment enters, choose a land type.
//! Each land of the chosen type has phasing. (It phases in or out before its controller untaps
//! during each of their untap steps. While it's phased out, it's treated as though it doesn't
//! exist.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shimmer
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::LandType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Chosen(ChosenKind::LandType),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::PHASING)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIMMER: &str = Card::Shimmer;
    const VENOM: &str = Card::PsychicVenom;
    const RIPPLE: &str = Card::RealityRipple;
    const TERRAIN: &str = Card::PhantasmalTerrain;
    const DESERT: &str = Card::Desert;
    const ISLAND: &str = Card::Island;
    const FOREST: &str = Card::Forest;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        // Turn 2: the opponent's Aura and then Reality Ripple. Turn 3: the Forest phases in with
        // the Aura and, having been phased out as the step began, doesn't phase out again.
        Scenario::new("a chosen Forest phases, with an opponent's Aura, around another effect")
            .interaction(&[VENOM, RIPPLE])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, FOREST])
            .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[SHIMMER])
            .hand(P1, &[VENOM, RIPPLE])
            .library(P0, &[ISLAND; 8])
            .library(P1, &[ISLAND; 8])
            .actions(&[
                ME.casts(SHIMMER),
                Resolve,
                ME.chooses_named("Forest"),
                ME.controls(FOREST, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(VENOM),
                THEM.targets(FOREST),
                Resolve,
                THEM.casts(RIPPLE),
                THEM.targets(FOREST),
                Resolve,
                ME.controls(FOREST, 0),
                THEM.controls(VENOM, 0),
                advance_to(3, TurnStep::Upkeep),
                ME.controls(FOREST, 1),
                THEM.controls(VENOM, 1),
                advance_to(5, TurnStep::Upkeep),
                ME.controls(FOREST, 0),
                THEM.controls(VENOM, 0),
                ME.controls(ISLAND, 4),
                advance_to(7, TurnStep::Upkeep),
                ME.controls(FOREST, 1),
                THEM.controls(VENOM, 1),
            ]),
        Scenario::new("a land that changes its type gains or loses phasing")
            .interaction(&[TERRAIN])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, FOREST, PLAINS])
            .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[SHIMMER])
            .hand(P1, &[TERRAIN, TERRAIN])
            .library(P0, &[ISLAND; 8])
            .library(P1, &[ISLAND; 8])
            .actions(&[
                ME.casts(SHIMMER),
                Resolve,
                ME.chooses_named("Forest"),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(TERRAIN),
                THEM.targets(FOREST),
                Resolve,
                THEM.chooses_named("Mountain"),
                THEM.casts(TERRAIN),
                THEM.targets(PLAINS),
                Resolve,
                THEM.chooses_named("Forest"),
                advance_to(3, TurnStep::Upkeep),
                ME.controls(FOREST, 1),
                ME.controls(PLAINS, 0),
                THEM.controls(TERRAIN, 1),
            ]),
        // A nonbasic land type is a land type too, as the 2004 ruling says.
        Scenario::new("a nonbasic land type can be chosen")
            .interaction(&[DESERT])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, FOREST])
            .battlefield(P1, &[DESERT])
            .hand(P0, &[SHIMMER])
            .library(P0, &[ISLAND; 8])
            .library(P1, &[ISLAND; 8])
            .actions(&[
                ME.casts(SHIMMER),
                Resolve,
                ME.chooses_named("Desert"),
                advance_to(2, TurnStep::Upkeep),
                THEM.controls(DESERT, 0),
                ME.controls(FOREST, 1),
                advance_to(3, TurnStep::Upkeep),
                ME.controls(FOREST, 1),
            ]),
    ];
}
