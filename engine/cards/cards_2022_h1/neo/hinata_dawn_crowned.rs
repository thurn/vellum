// Generated from the card store by `just card header`: notes go below the end marker.
//! Hinata, Dawn-Crowned {1}{U}{R}{W}
//! Legendary Creature — Kirin Spirit, 4/4
//!
//! Flying, trample
//! Spells you cast cost {1} less to cast for each target.
//! Spells your opponents cast cost {1} more to cast for each target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HinataDawnCrowned
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessPerTarget(1),
        )),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Any,
            SpellCost::MorePerTarget(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HINATA: &str = Card::HinataDawnCrowned;
    const WRAP: &str = Card::WrapInFlames;
    const SURGE: &str = Card::OverwhelmingSurge;

    pub const SCENARIOS: &[Scenario] = &[
        // {3}{R} less {1} for each target: one target would cost {2}{R}.
        Scenario::new("two lands cast Wrap in Flames on two or three creatures, not on fewer")
            .interaction(&[WRAP])
            .battlefield(P0, &[HINATA, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .hand(P0, &[WRAP])
            .actions(&[
                ME.casts(WRAP),
                ME.deciding(DecisionKind::TargetCount, 2),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::Flier),
                ME.tapped(Card::Mountain, 2),
                Resolve,
                ME.has(Zone::Graveyard, WRAP, 1),
            ]),
        // {2}{R} less {1} for the target of each mode: one mode alone would cost {1}{R}.
        Scenario::new("one land casts Overwhelming Surge with both of its modes")
            .interaction(&[SURGE])
            .battlefield(P0, &[HINATA, Card::Mountain])
            .battlefield(P1, &[Prop::Flier, Prop::Artifact])
            .hand(P0, &[SURGE])
            .actions(&[
                ME.casts(SURGE),
                ME.deciding(DecisionKind::Mode, 2),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.targets(Prop::Flier),
                ME.tapped(Card::Mountain, 1),
                Resolve,
                THEM.controls(Prop::Flier, 0),
                THEM.controls(Prop::Artifact, 0),
            ]),
    ];
}
