// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Curse {1}{U}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! Enchanted permanent has phasing. (It phases in or out before its controller untaps during each
//! of their untap steps. While it's phased out, it's treated as though it doesn't exist.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisCurse
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::PHASING)],
        }),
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
    const CURSE: &str = Card::TeferisCurse;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it returns with the opponent's Aura on it, then phases out again")
                .interaction(&[PACIFISM, RIPPLE])
                .battlefield(P0, &[ISLAND, ISLAND, WALL])
                .battlefield(P1, &[PLAINS, PLAINS, ISLAND, ISLAND, WALL])
                .hand(P0, &[CURSE])
                .hand(P1, &[PACIFISM, RIPPLE])
                .library(P0, &[ISLAND; 8])
                .library(P1, &[ISLAND; 8])
                .actions(&[
                    ME.casts(CURSE),
                    ME.targets(WALL),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(PACIFISM),
                    THEM.targets(WALL),
                    Resolve,
                    THEM.casts(RIPPLE),
                    THEM.targets(WALL),
                    Resolve,
                    ME.controls(WALL, 0),
                    THEM.controls(PACIFISM, 0),
                    ME.controls(CURSE, 0),
                    advance_to(3, TurnStep::Upkeep),
                    ME.controls(WALL, 1),
                    THEM.controls(PACIFISM, 1),
                    ME.controls(CURSE, 1),
                    advance_to(5, TurnStep::Upkeep),
                    ME.controls(WALL, 0),
                    THEM.controls(PACIFISM, 0),
                    ME.controls(CURSE, 0),
                ]),
        ];
}
