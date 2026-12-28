// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruric Thar, Magecrusher {5}{G}{G}
//! Legendary Creature — Ogre Warrior, 7/7
//!
//! This spell can't be countered.
//! Reach, vigilance, trample
//! Ruric Thar has hexproof as long as they haven't dealt combat damage yet. (They can't be the
//! target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuricTharMagecrusher
    .keywords(
        Keywords::REACH
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Not(&Condition::Is(
                Objects::This,
                has_dealt_combat_damage(),
            ))),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::RuricTharMagecrusher;
    const PILLAR: &str = Card::PillarOfFlame;
    const BEARS: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::setup()
            .titled("Ruric Thar loses hexproof once they have dealt combat damage")
            .interaction(&[PILLAR])
            .battlefield(P0, &[SELF])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[PILLAR])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.attacks_with(SELF),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(13),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(PILLAR),
                THEM.targets(SELF),
                Resolve,
                ME.controls(SELF, 1),
                THEM.has(Zone::Graveyard, PILLAR, 1),
            ]),
        Scenario::setup()
            .titled("Damage that Ruric Thar deals in a fight is not combat damage")
            .interaction(&[PILLAR, Card::PreyUpon])
            .battlefield(P0, &[SELF, Card::Forest])
            .hand(P0, &[Card::PreyUpon])
            .battlefield(P1, &[BEARS, Card::Mountain])
            .hand(P1, &[PILLAR])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(Card::PreyUpon),
                Resolve,
                THEM.controls(BEARS, 0),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                // The only targets are the players: Ruric Thar still has hexproof.
                THEM.casts(PILLAR),
                THEM.deciding(DecisionKind::Target, 2),
            ]),
    ];
}
