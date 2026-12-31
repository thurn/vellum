// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloak of Invisibility {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has phasing and can't be blocked except by Walls. (It phases in or out before
//! its controller untaps during each of their untap steps. While it's phased out, it's treated as
//! though it doesn't exist.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloakOfInvisibility
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::PHASING)],
        }),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::OnlyMatching(&Filter::Subtype(Subtype::Wall)),
        ))
        .in_paragraph_before(),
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
    const CLOAK: &str = Card::CloakOfInvisibility;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it returns with the opponent's Aura on it, then phases out again")
                .interaction(&[PACIFISM, RIPPLE])
                .battlefield(P0, &[ISLAND, ISLAND, WALL])
                .battlefield(P1, &[PLAINS, PLAINS, ISLAND, ISLAND, WALL])
                .hand(P0, &[CLOAK])
                .hand(P1, &[PACIFISM, RIPPLE])
                .library(P0, &[ISLAND; 8])
                .library(P1, &[ISLAND; 8])
                .actions(&[
                    ME.casts(CLOAK),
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
                    ME.controls(CLOAK, 0),
                    advance_to(3, TurnStep::Upkeep),
                    ME.controls(WALL, 1),
                    THEM.controls(PACIFISM, 1),
                    ME.controls(CLOAK, 1),
                    advance_to(5, TurnStep::Upkeep),
                    ME.controls(WALL, 0),
                    THEM.controls(PACIFISM, 0),
                    ME.controls(CLOAK, 0),
                ]),
        ];
}
