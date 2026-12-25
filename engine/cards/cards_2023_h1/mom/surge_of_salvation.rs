// Generated from the card store by `just card header`: notes go below the end marker.
//! Surge of Salvation {W}
//! Instant
//!
//! You and permanents you control gain hexproof until end of turn. Prevent all damage that black
//! and/or red sources would deal to creatures you control this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLACK_OR_RED: Filter = Filter::Colors(Colors::BLACK.union(Colors::RED));

pub static CARD: CardDef = Printed::SurgeOfSalvation
    .abilities(&[Ability::spell().effect(&sequence(&[
        change_rule(
            &RuleChange {
                players: you(),
                what: Governed::Player(PlayerRules::HEXPROOF),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::Whose(&you())),
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        ),
        prevent_all_damage_from(
            &BLACK_OR_RED,
            Recipients::Permanents(permanents(creature_you_control())),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SURGE: &str = Card::SurgeOfSalvation;
    const FALLOUT: &str = Card::VolcanicFallout;
    const SHOCK: &str = Card::Shock;
    const BALLISTA: &str = Card::WalkingBallista;
    const WISPS: &str = Card::CrimsonWisps;
    const SORCERER: &str = Card::ProdigalSorcerer;
    const MINE: &str = Prop::Vanilla;
    const PLAINS: &str = Card::Plains;
    const ISLAND: &str = Card::Island;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Surge of Salvation stops a red instant's damage to your creatures only")
            .interaction(&[FALLOUT])
            .battlefield(P0, &[PLAINS, MINE])
            .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MINE])
            .hand(P0, &[SURGE])
            .hand(P1, &[FALLOUT])
            .actions(&[
                ME.casts(SURGE),
                Resolve,
                ME.passes(),
                THEM.casts(FALLOUT),
                ME.controls(MINE, 1),
                THEM.controls(MINE, 0),
                ME.life(18),
                THEM.life(18),
            ]),
        // Hexproof is for the permanents there as the spell resolves, so a creature that arrives
        // later can be the target, and the shield covers it all the same.
        Scenario::new("Surge of Salvation protects a creature that arrives later from a red spell")
            .interaction(&[SHOCK])
            .battlefield(P0, &[PLAINS, ISLAND, ISLAND])
            .battlefield(P1, &[MOUNTAIN])
            .hand(P0, &[SURGE, MINE])
            .hand(P1, &[SHOCK])
            .actions(&[
                ME.casts(SURGE),
                Resolve,
                ME.casts(MINE),
                Resolve,
                ME.passes(),
                THEM.casts(SHOCK),
                THEM.targets(MINE),
                THEM.has(Zone::Graveyard, SHOCK, 1),
                ME.controls(MINE, 1),
            ]),
        // Crimson Wisps makes the colorless Walking Ballista red, and removing its last counter
        // kills it before its ability resolves: only on the battlefield was it red.
        Scenario::new("Surge of Salvation reads a source that has left as it last existed")
            .interaction(&[BALLISTA, WISPS])
            .battlefield(P0, &[PLAINS, ISLAND, ISLAND])
            .battlefield(P1, &[MOUNTAIN])
            .permanents(
                P1,
                &[Permanent::new(BALLISTA).counters(CounterKind::PlusOne, 1)],
            )
            .library(P0, &[MOUNTAIN; 3])
            .library(P1, &[MOUNTAIN; 3])
            .hand(P0, &[SURGE, MINE])
            .hand(P1, &[WISPS])
            .actions(&[
                ME.casts(SURGE),
                Resolve,
                ME.casts(MINE),
                Resolve,
                ME.passes(),
                THEM.casts(WISPS),
                THEM.targets(BALLISTA),
                Resolve,
                ME.passes(),
                THEM.activates(BALLISTA, 2),
                THEM.targets(MINE),
                THEM.has(Zone::Graveyard, BALLISTA, 1),
                ME.controls(MINE, 1),
            ]),
        Scenario::new("Surge of Salvation lets a blue source's damage through")
            .interaction(&[SORCERER])
            .battlefield(P0, &[PLAINS, ISLAND, ISLAND])
            .battlefield(P1, &[SORCERER])
            .hand(P0, &[SURGE, MINE])
            .actions(&[
                ME.casts(SURGE),
                Resolve,
                ME.casts(MINE),
                Resolve,
                ME.passes(),
                THEM.activates(SORCERER, 0),
                THEM.targets(MINE),
                ME.controls(MINE, 0),
            ]),
    ];
}
